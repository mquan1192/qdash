//! Nói chuyện với nơi đăng nhập và giữ phiên. Mã đăng nhập do `openidconnect` kiểm, không tự viết.

use crate::{Access, Config};
use openidconnect::{
    AdditionalClaims, AsyncHttpClient, AuthorizationCode, Client, ClientId, ClientSecret,
    CsrfToken, EmptyExtraTokenFields, EndSessionUrl, EndpointMaybeSet, EndpointNotSet, EndpointSet,
    HttpClientError, HttpRequest, HttpResponse, IdToken, IdTokenFields, IssuerUrl, LogoutRequest,
    Nonce, OAuth2TokenResponse, PkceCodeChallenge, PkceCodeVerifier, PostLogoutRedirectUrl,
    ProviderMetadataWithLogout, RedirectUrl, RefreshToken, RequestTokenError, Scope,
    StandardErrorResponse, StandardTokenResponse, TokenResponse,
    core::{
        CoreAuthDisplay, CoreAuthPrompt, CoreAuthenticationFlow, CoreErrorResponseType,
        CoreGenderClaim, CoreJsonWebKey, CoreJweContentEncryptionAlgorithm,
        CoreJwsSigningAlgorithm, CoreRevocableToken, CoreRevocationErrorResponse,
        CoreTokenIntrospectionResponse, CoreTokenType,
    },
    http::StatusCode,
    url::Url,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::OwnedMutexGuard;

/// Mỗi phiên tốn khoảng 3,5 KiB (đo 30/12/2026), nên mức này nằm trong `MemoryMax=64M` của dịch vụ.
const SESSIONS_MAX: usize = 10_000;
/// Số phiên một người giữ được cùng lúc ở một trang. Quá số này thì phiên cũ nhất của chính người đó
/// bị bỏ, không ảnh hưởng người khác.
pub const SESSIONS_PER_PERSON: usize = 20;
const META_MAX_AGE: i64 = 3600;
/// Mã không kiểm được thì đọc lại khóa, nhưng không dày hơn mức này.
const META_MIN_AGE: i64 = 30;
/// Nơi đăng nhập vừa không trả lời thì chờ chừng này giây mới hỏi lại, để trang không bị chậm theo.
const RETRY_AFTER: i64 = 15;
const RETRY_KEEP: Duration = Duration::from_secs(RETRY_AFTER.unsigned_abs());
/// Trước khi đưa người xem sang nơi đăng nhập hoặc xin mã mới, hỏi xem nó còn trả lời không, chờ tối đa
/// chừng này.
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);
/// Một lần hỏi hỏng chưa nói lên gì: đường qua Cloudflare có lúc rớt rồi nối lại ngay. Nên hỏi lần nữa.
const PROBE_TRIES: u32 = 2;
const PROBE_PAUSE: Duration = Duration::from_millis(300);
/// Người dùng tự bấm thì kết quả hỏng cũ hơn chừng này phải hỏi lại, không thì nút Thử lại không có tác dụng
/// trong `RETRY_AFTER` giây.
const CLICK_AFTER: Duration = Duration::from_secs(2);
/// Vừa thấy nơi đăng nhập trả lời thì chừng này sau mới hỏi lại. Đủ cho `/api/me` rồi `/auth/login` liền
/// sau dùng chung một lần hỏi; dài hơn thì nơi đăng nhập vừa dừng vẫn có người bị đưa sang.
const PROBE_KEEP: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct GroupClaims {
    /// `None`: mã không nói gì về nhóm. Khác với danh sách rỗng, là người chưa có nhóm nào.
    #[serde(default)]
    groups: Option<Vec<String>>,
}
impl AdditionalClaims for GroupClaims {}

type Token = IdToken<
    GroupClaims,
    CoreGenderClaim,
    CoreJweContentEncryptionAlgorithm,
    CoreJwsSigningAlgorithm,
>;
type Tokens = StandardTokenResponse<
    IdTokenFields<
        GroupClaims,
        EmptyExtraTokenFields,
        CoreGenderClaim,
        CoreJweContentEncryptionAlgorithm,
        CoreJwsSigningAlgorithm,
    >,
    CoreTokenType,
>;
type OidcClient = Client<
    GroupClaims,
    CoreAuthDisplay,
    CoreGenderClaim,
    CoreJweContentEncryptionAlgorithm,
    CoreJsonWebKey,
    CoreAuthPrompt,
    StandardErrorResponse<CoreErrorResponseType>,
    Tokens,
    CoreTokenIntrospectionResponse,
    CoreRevocableToken,
    CoreRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

/// Người đang đăng nhập. Khóa dữ liệu theo `sub`; email đổi được.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub sub: String,
    pub email: String,
    pub name: String,
    /// `None`: phiên đang được giữ tạm vì nơi đăng nhập không trả lời.
    groups: Option<Vec<String>>,
}

impl User {
    /// Người này có được mở mục `section` không, tức có nhóm `app:<section>`. Mục luôn tắt sẵn, kể cả
    /// ở trang bật sẵn, và đóng ngay khi không kiểm lại được với nơi đăng nhập.
    ///
    /// Trong handler: `user.may("health-thuoc")?`.
    pub fn may(&self, section: &str) -> Result<(), Refused> {
        match &self.groups {
            None => Err(Refused::Unavailable),
            Some(g) if Access::ClosedByDefault.allows(section, g) => Ok(()),
            Some(_) => Err(Refused::Denied),
        }
    }
}

/// Vì sao không vào được.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Chưa đăng nhập, hết phiên, hoặc nơi đăng nhập không cấp mã nữa.
    SignedOut,
    /// Đăng nhập đúng nhưng bị tắt ở trang này, hoặc chưa được bật ở mục này.
    Denied,
    /// Nơi đăng nhập không trả lời.
    Unavailable,
    /// Yêu cầu ghi không đến từ chính trang này.
    CrossSite,
}

/// Cách hỏi nơi đăng nhập.
///
/// `idp_hint` chỉ được gửi khi ở đó không còn phiên. Còn phiên mà gửi thì trang của Rauthy mở hai
/// lượt đăng nhập một lúc, và hỏng với "invalid PKCE verifier" (docs/07). Vì vậy nút Đăng nhập hỏi
/// `Session` trước, không có phiên mới sang `Person`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Trang tự hỏi, người dùng không bấm gì: không được thì thôi.
    Silent,
    /// Người dùng bấm: dùng phiên có sẵn, không có thì hỏi tiếp bằng `Person`.
    Session,
    /// Đưa người dùng tới Google.
    Person,
}

/// Đường đưa trình duyệt tới nơi đăng nhập.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Thẳng tới Rauthy. Còn phiên thì trang của nó hiện ra khoảng nửa giây.
    Direct,
    /// Qua trạm `/silent` cùng tên miền với Rauthy: chỉ có chuyển hướng, không hiện trang nào.
    Station,
}

impl Way {
    /// Lượt qua trạm hỏng theo cách mà đi thẳng tới Rauthy một lần thì gỡ được: trạm không hỏi được tới
    /// nơi, hoặc người bấm Đăng nhập đang mang phiên của tài khoản không được vào. Trang của Rauthy có nút
    /// Google để đổi tài khoản, trạm thì không.
    pub fn failed(self, ask: Ask, error: &str) -> bool {
        self == Self::Station
            && (error == "temporarily_unavailable"
                || ask == Ask::Session && error == "access_denied")
    }
}

/// Header trạm gắn vào mọi câu trả lời khi được hỏi không kèm tham số nào.
const STATION_HEADER: &str = "x-qid-silent";

/// Đường gọi tới nơi đăng nhập. Máy chủ hỏng (5xx) hoặc bảo gọi thưa đi (429) thì chưa nói gì về người
/// dùng, nên tính là không trả lời, không lẫn với bị từ chối, kể cả khi nội dung là JSON có `error`.
struct Http(reqwest::Client);

impl<'c> AsyncHttpClient<'c> for Http {
    type Error = HttpClientError<reqwest::Error>;
    type Future = Pin<Box<dyn Future<Output = Result<HttpResponse, Self::Error>> + Send + 'c>>;

    fn call(&'c self, request: HttpRequest) -> Self::Future {
        Box::pin(async move {
            let response = self.0.call(request).await?;
            let status = response.status();
            if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
                return Err(HttpClientError::Other(format!("trả về {status}")));
            }
            Ok(response)
        })
    }
}

struct Session {
    user: User,
    refresh: Option<RefreshToken>,
    id_token: Token,
    /// Nhóm quyền đã được một mã còn hạn tới lúc này xác nhận.
    checked_until: i64,
    retry_at: i64,
}

/// Một dòng trong sổ phiên. Phần không đổi để ngoài khóa, nên dọn sổ không phải chờ.
struct Entry {
    sub: String,
    opened: Instant,
    ends_at: i64,
    session: Arc<tokio::sync::Mutex<Session>>,
}

struct Oidc {
    client: OidcClient,
    end_session: Option<EndSessionUrl>,
}

#[derive(Default)]
struct Cache {
    value: Option<Arc<Oidc>>,
    read_at: i64,
    failed_at: i64,
}

/// Lần hỏi gần nhất: lúc nào, có trả lời không.
type Probe = tokio::sync::Mutex<Option<(Instant, bool)>>;

struct Inner {
    config: Config,
    http: Http,
    issuer: IssuerUrl,
    redirect: RedirectUrl,
    home: Url,
    /// Địa chỉ trạm, cùng gốc với nơi đăng nhập. `None`: không dùng.
    station: Option<Url>,
    oidc: tokio::sync::Mutex<Cache>,
    probe: Probe,
    station_probe: Probe,
    sessions: Mutex<HashMap<String, Entry>>,
}

/// Nối trang với nơi đăng nhập. Sao chép rẻ, các bản dùng chung phiên.
#[derive(Clone)]
pub struct Qid(Arc<Inner>);

/// Một lượt đăng nhập đang dở, nằm trong cookie của trình duyệt đã bắt đầu nó.
pub struct Started {
    pub url: String,
    /// Đường thật sự đi: trạm không trả lời thì là `Direct`.
    pub way: Way,
    pub state: String,
    pub nonce: String,
    pub verifier: String,
}

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

fn log(what: &str, e: &dyn std::error::Error) {
    let why: Vec<String> = std::iter::successors(Some(e), |e| e.source())
        .map(ToString::to_string)
        .collect();
    eprintln!("qid: {what}: {}", why.join(": "));
}

impl Qid {
    pub fn new(config: Config) -> Result<Self, String> {
        Self::at(config, "/auth/callback", "/")
    }

    /// Như [`Qid::new`], cho trang tự viết các đường đăng nhập thay vì dùng [`Qid::routes`]:
    /// `callback` là đường nhận mã, `home` là nơi về sau khi đăng xuất.
    pub fn at(config: Config, callback: &str, home: &str) -> Result<Self, String> {
        let issuer =
            IssuerUrl::new(config.issuer.clone()).map_err(|e| format!("QID_ISSUER: {e}"))?;
        let redirect = RedirectUrl::new(config.redirect_url.clone())
            .map_err(|e| format!("QID_REDIRECT_URL: {e}"))?;
        for (name, url) in [
            ("QID_ISSUER", issuer.url()),
            ("QID_REDIRECT_URL", redirect.url()),
        ] {
            let local = url.host_str() == Some("localhost");
            if url.scheme() != "https" && !(local && url.scheme() == "http") {
                return Err(format!("{name} phải là https"));
            }
        }
        if redirect.url().path() != callback || redirect.url().query().is_some() {
            return Err(format!("QID_REDIRECT_URL phải kết thúc bằng {callback}"));
        }
        let home = redirect.url().join(home).map_err(|e| e.to_string())?;
        let station = if config.silent {
            Some(issuer.url().join("/silent").map_err(|e| e.to_string())?)
        } else {
            None
        };
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self(Arc::new(Inner {
            config,
            http: Http(http),
            issuer,
            redirect,
            home,
            station,
            oidc: tokio::sync::Mutex::default(),
            probe: Probe::default(),
            station_probe: Probe::default(),
            sessions: Mutex::default(),
        })))
    }

    pub(crate) fn open_by_default(&self) -> bool {
        self.0.config.access == Access::OpenByDefault
    }

    /// Nơi về sau khi đăng xuất; với trang thường là địa chỉ gốc, có `/` ở cuối.
    pub(crate) fn home(&self) -> &Url {
        &self.0.home
    }

    async fn oidc(&self, max_age: i64) -> Result<Arc<Oidc>, Refused> {
        let mut c = self.0.oidc.lock().await;
        let now = now();
        if let Some(v) = c.value.as_ref().filter(|_| now - c.read_at < max_age) {
            return Ok(Arc::clone(v));
        }
        if now - c.failed_at >= RETRY_AFTER {
            match self.discover().await {
                Ok(v) => {
                    c.value = Some(Arc::new(v));
                    c.read_at = now;
                }
                // Tính từ lúc biết là hỏng: chờ mạng có thể lâu hơn `RETRY_AFTER`.
                Err(()) => c.failed_at = self::now(),
            }
        }
        // Bản cũ vẫn dùng được: địa chỉ không đổi, khóa thay mỗi tháng.
        c.value.clone().ok_or(Refused::Unavailable)
    }

    async fn discover(&self) -> Result<Oidc, ()> {
        let meta = ProviderMetadataWithLogout::discover_async(self.0.issuer.clone(), &self.0.http)
            .await
            // QID_ISSUER sai cũng rơi vào đây, nên phải ghi lý do.
            .map_err(|e| log("không đọc được cấu hình nơi đăng nhập", &e))?;
        let end_session = meta.additional_metadata().end_session_endpoint.clone();
        let c = &self.0.config;
        let client = OidcClient::from_provider_metadata(
            meta,
            ClientId::new(c.client_id.clone()),
            Some(ClientSecret::new(c.client_secret.clone())),
        )
        .set_redirect_uri(self.0.redirect.clone());
        Ok(Oidc {
            client,
            end_session,
        })
    }

    /// Nơi đăng nhập có đang trả lời không. Trình duyệt đã sang đó rồi thì trang không cứu được nữa,
    /// nên phải hỏi trước. Nhiều người cùng chờ thì dùng chung một lần hỏi.
    pub(crate) async fn answers(&self) -> bool {
        self.answers_since(RETRY_KEEP).await
    }

    /// Như [`Self::answers`], nhưng kết quả hỏng chỉ dùng lại trong `keep`.
    async fn answers_since(&self, keep: Duration) -> bool {
        remembered(&self.0.probe, keep, self.probe()).await
    }

    /// Trạm có ở đó và nhận thêm lượt không. Nơi đăng nhập bản cũ chưa có trạm, mà trình duyệt đã sang rồi
    /// thì trang không cứu được, nên cũng phải hỏi trước.
    async fn station_answers(&self) -> bool {
        let Some(station) = &self.0.station else {
            return false;
        };
        let ask = async {
            let http = &self.0.http.0;
            let answer = http.get(station.clone()).timeout(PROBE_TIMEOUT).send();
            answer
                .await
                .is_ok_and(|a| a.status().is_success() && a.headers().contains_key(STATION_HEADER))
        };
        remembered(&self.0.station_probe, RETRY_KEEP, ask).await
    }

    /// Nơi đăng nhập có trả lời không, và trạm có dùng được không. Hỏi song song, để người bấm không phải
    /// chờ hai lượt đi về.
    pub(crate) async fn ready(&self) -> (bool, bool) {
        self.ready_since(RETRY_KEEP).await
    }

    async fn ready_since(&self, keep: Duration) -> (bool, bool) {
        let qid = self.clone();
        let station = tokio::spawn(async move { qid.station_answers().await });
        if self.answers_since(keep).await {
            (true, station.await.unwrap_or(false))
        } else {
            (false, false)
        }
    }

    /// Hỏi tối đa `PROBE_TRIES` lần. Lần nào hỏng cũng ghi lý do, kể cả khi lần sau được.
    async fn probe(&self) -> bool {
        let Ok(url) = self.0.issuer.join(".well-known/openid-configuration") else {
            return false;
        };
        for turn in 1..=PROBE_TRIES {
            let start = Instant::now();
            let e = match self.ask_issuer(url.clone()).await {
                Ok(issuer) if issuer == self.0.issuer.as_str() => return true,
                Ok(issuer) => {
                    eprintln!("qid: nơi đăng nhập tự nhận là {issuer}, khác QID_ISSUER");
                    return false;
                }
                Err(e) => e,
            };
            let ms = start.elapsed().as_millis();
            log(
                &format!("hỏi nơi đăng nhập hỏng, lần {turn}/{PROBE_TRIES}, sau {ms} ms"),
                &e,
            );
            // Đang bị bảo gọi thưa đi thì không gọi thêm.
            if e.status() == Some(StatusCode::TOO_MANY_REQUESTS) {
                return false;
            }
            if turn < PROBE_TRIES {
                tokio::time::sleep(PROBE_PAUSE).await;
            }
        }
        false
    }

    /// Chỉ tính là trả lời khi nhận đúng cấu hình của nơi đăng nhập: Caddy và Cloudflare vẫn trả
    /// trang lỗi khi máy phía sau dừng.
    async fn ask_issuer(&self, url: Url) -> Result<serde_json::Value, reqwest::Error> {
        let answer = self.0.http.0.get(url).timeout(PROBE_TIMEOUT).send().await?;
        let mut meta: serde_json::Value = answer.error_for_status()?.json().await?;
        Ok(meta
            .get_mut("issuer")
            .map_or_else(Default::default, serde_json::Value::take))
    }

    pub(crate) fn session_seconds(&self) -> i64 {
        i64::try_from(self.0.config.session_max_age.as_secs()).unwrap_or(i64::MAX)
    }

    /// Các mục của trang mà người này được mở, cho `/api/me`.
    pub(crate) fn open_sections(&self, user: &User) -> Vec<&str> {
        let all = self.0.config.sections.iter().map(String::as_str);
        all.filter(|s| user.may(s).is_ok()).collect()
    }

    pub(crate) fn has_hint(&self) -> bool {
        self.0.config.idp_hint.is_some()
    }

    /// Địa chỉ để đưa người xem sang nơi đăng nhập. Nơi đó không trả lời thì `Unavailable`, và người
    /// xem ở lại trang này. `Person` luôn đi thẳng; `Station` mà trạm không trả lời thì cũng đi thẳng.
    pub async fn begin(&self, ask: Ask, way: Way) -> Result<Started, Refused> {
        let keep = if ask == Ask::Silent {
            RETRY_KEEP
        } else {
            CLICK_AFTER
        };
        let (answers, station) = if way == Way::Station && ask != Ask::Person {
            self.ready_since(keep).await
        } else {
            (self.answers_since(keep).await, false)
        };
        if !answers {
            return Err(Refused::Unavailable);
        }
        let oidc = self.oidc(META_MAX_AGE).await?;
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let mut req = oidc
            .client
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            .add_scopes(["email", "profile", "groups"].map(|s| Scope::new(s.into())))
            .set_pkce_challenge(challenge);
        if ask != Ask::Person {
            req = req.add_prompt(CoreAuthPrompt::None);
        } else if let Some(hint) = &self.0.config.idp_hint {
            req = req.add_extra_param("idp_hint", hint.clone());
        }
        let (url, state, nonce) = req.url();
        let (url, way) = match self.0.station.clone().filter(|_| station) {
            Some(mut station) => {
                station.set_query(url.query());
                (station, Way::Station)
            }
            None => (url, Way::Direct),
        };
        Ok(Started {
            url: url.to_string(),
            way,
            state: state.into_secret(),
            nonce: nonce.secret().clone(),
            verifier: verifier.into_secret(),
        })
    }

    /// Đổi mã lấy phiên. Trả về giá trị của cookie phiên.
    pub async fn finish(
        &self,
        code: String,
        nonce: String,
        verifier: String,
    ) -> Result<String, Refused> {
        let oidc = self.oidc(META_MAX_AGE).await?;
        let tokens = oidc
            .client
            .exchange_code(AuthorizationCode::new(code))
            .map_err(|_| Refused::Unavailable)?
            .set_pkce_verifier(PkceCodeVerifier::new(verifier))
            .request_async(&self.0.http)
            .await
            .map_err(token_error)?;
        let (user, id_token, checked_until) = self.read(&tokens, Some(&Nonce::new(nonce))).await?;
        let now = now();
        let entry = Entry {
            sub: user.sub.clone(),
            opened: Instant::now(),
            ends_at: now.saturating_add(self.session_seconds()),
            session: Arc::new(tokio::sync::Mutex::new(Session {
                user,
                refresh: tokens.refresh_token().cloned(),
                id_token,
                checked_until,
                retry_at: 0,
            })),
        };
        let id = CsrfToken::new_random_len(32).into_secret();
        let mut all = self.sessions();
        all.retain(|_, e| e.ends_at > now);
        let mine = all.values().filter(|e| e.sub == entry.sub).count();
        if mine >= SESSIONS_PER_PERSON {
            drop_oldest(&mut all, |e| e.sub == entry.sub);
        }
        // Đầy vì quá nhiều người: bỏ phiên cũ nhất, để người đến sau không bị khóa ngoài.
        if all.len() >= SESSIONS_MAX {
            eprintln!("qid: quá nhiều phiên, bỏ phiên cũ nhất");
            drop_oldest(&mut all, |_| true);
        }
        all.insert(id.clone(), entry);
        Ok(id)
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.0
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Kiểm chữ ký, nơi cấp, trang nhận, hạn, nonce, rồi nhóm quyền.
    async fn read(
        &self,
        tokens: &Tokens,
        nonce: Option<&Nonce>,
    ) -> Result<(User, Token, i64), Refused> {
        let token = tokens.id_token().ok_or(Refused::SignedOut)?;
        let mut last = None;
        // Lần hai đọc lại khóa: nơi đăng nhập thay khóa mỗi tháng.
        for max_age in [META_MAX_AGE, META_MIN_AGE] {
            let oidc = self.oidc(max_age).await?;
            let verifier = oidc.client.id_token_verifier();
            let claims = match nonce {
                Some(n) => token.claims(&verifier, n),
                // Mã xin lại được phép không có nonce (OpenID Connect Core, 12.2).
                None => token.claims(&verifier, |_: Option<&Nonce>| Ok(())),
            };
            let claims = match claims {
                Ok(c) => c,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            let c = &self.0.config;
            // Không có danh sách nhóm thì không biết ai đang bị tắt, nên không cho ai vào.
            let Some(groups) = &claims.additional_claims().groups else {
                eprintln!("qid: mã đăng nhập thiếu nhóm quyền, xem scope `groups` của client");
                return Err(Refused::Denied);
            };
            if !c.access.allows(&c.site, groups) {
                return Err(Refused::Denied);
            }
            let part = |n: Option<&str>| n.unwrap_or_default().trim().to_owned();
            let given = part(
                claims
                    .given_name()
                    .and_then(|n| n.get(None))
                    .map(|n| n.as_str()),
            );
            let family = part(
                claims
                    .family_name()
                    .and_then(|n| n.get(None))
                    .map(|n| n.as_str()),
            );
            let user = User {
                sub: claims.subject().as_str().to_owned(),
                email: claims.email().map_or("", |e| e.as_str()).to_owned(),
                name: format!("{given} {family}").trim().to_owned(),
                groups: Some(groups.clone()),
            };
            return Ok((user, token.clone(), claims.expiration().timestamp()));
        }
        if let Some(e) = last {
            log("mã đăng nhập không hợp lệ", &e);
        }
        Err(Refused::SignedOut)
    }

    /// Người đứng sau một cookie phiên. Mã hết hạn (10 phút) thì xin mã mới, nên bị tắt quyền là ra
    /// trong khoảng đó.
    pub async fn session(&self, id: &str) -> Result<User, Refused> {
        let found = self
            .sessions()
            .get(id)
            .map(|e| (Arc::clone(&e.session), e.ends_at));
        let (session, ends_at) = found.ok_or(Refused::SignedOut)?;
        let s = session.lock_owned().await;
        let now = now();
        if ends_at <= now {
            self.end(id);
            return Err(Refused::SignedOut);
        }
        if s.checked_until > now {
            return Ok(s.user.clone());
        }
        // Refresh token chỉ dùng được một lần. Người xem rời trang thì axum bỏ dở yêu cầu này, nên phần
        // xin mã chạy riêng cho xong, không thì mất mã mới và mất phiên.
        let (qid, id) = (self.clone(), id.to_owned());
        tokio::spawn(async move { qid.renew(&id, s).await })
            .await
            .unwrap_or(Err(Refused::Unavailable))
    }

    /// Mã của phiên đã hết hạn: xin mã mới. Giữ khóa của phiên tới khi xong.
    async fn renew(&self, id: &str, mut s: OwnedMutexGuard<Session>) -> Result<User, Refused> {
        if s.retry_at <= now() {
            match self.recheck(&mut s).await {
                Ok(()) => return Ok(s.user.clone()),
                // Tính từ lúc biết là hỏng: chờ mạng có thể lâu hơn `RETRY_AFTER`.
                Err(Refused::Unavailable) => s.retry_at = now() + RETRY_AFTER,
                Err(e) => {
                    self.end(id);
                    return Err(e);
                }
            }
        }
        let grace = i64::try_from(self.0.config.offline_grace.as_secs()).unwrap_or(i64::MAX);
        if self.open_by_default() && now() < s.checked_until.saturating_add(grace) {
            return Ok(User {
                groups: None,
                ..s.user.clone()
            });
        }
        Err(Refused::Unavailable)
    }

    async fn recheck(&self, s: &mut Session) -> Result<(), Refused> {
        let refresh = s.refresh.clone().ok_or(Refused::SignedOut)?;
        // Hỏi trước bằng lần hỏi dùng chung: nơi đăng nhập treo thì cả trang chờ một lần, không phải mỗi
        // người chờ hết hạn của hai yêu cầu dưới đây.
        if !self.answers().await {
            return Err(Refused::Unavailable);
        }
        let oidc = self.oidc(META_MAX_AGE).await?;
        let tokens = oidc
            .client
            .exchange_refresh_token(&refresh)
            .map_err(|_| Refused::Unavailable)?
            .request_async(&self.0.http)
            .await
            .map_err(token_error)?;
        let (user, id_token, checked_until) = self.read(&tokens, None).await?;
        if user.sub != s.user.sub {
            return Err(Refused::SignedOut);
        }
        s.user = user;
        s.id_token = id_token;
        s.checked_until = checked_until;
        if let Some(next) = tokens.refresh_token() {
            s.refresh = Some(next.clone());
        }
        Ok(())
    }

    pub fn end(&self, id: &str) {
        self.sessions().remove(id);
    }

    /// Xóa phiên. Trả về địa chỉ đăng xuất ở nơi đăng nhập, nếu còn mã để chứng minh là ai.
    pub async fn sign_out(&self, id: &str) -> Option<String> {
        // Mã đưa kèm nên còn hạn; lỗi thì vẫn đăng xuất ở trang này.
        let _ = self.session(id).await;
        let entry = self.sessions().remove(id)?;
        let token = entry.session.lock().await.id_token.clone();
        let oidc = self.oidc(META_MAX_AGE).await.ok()?;
        let request = LogoutRequest::from(oidc.end_session.clone()?)
            .set_id_token_hint(&token)
            .set_post_logout_redirect_uri(PostLogoutRedirectUrl::from_url(self.0.home.clone()));
        Some(request.http_get_url().to_string())
    }
}

/// Kết quả hỏi gần nhất nếu còn mới, không thì hỏi lại. Nhiều người cùng chờ thì dùng chung một lần hỏi.
/// `keep`: kết quả hỏng dùng lại được bao lâu.
async fn remembered(last: &Probe, keep: Duration, ask: impl Future<Output = bool>) -> bool {
    let mut last = last.lock().await;
    if let Some((at, ok)) = *last {
        let keep = if ok { PROBE_KEEP } else { keep };
        if at.elapsed() < keep {
            return ok;
        }
    }
    let ok = ask.await;
    *last = Some((Instant::now(), ok));
    ok
}

/// Bỏ phiên mở lâu nhất trong các phiên `of` chọn.
fn drop_oldest(all: &mut HashMap<String, Entry>, of: impl Fn(&Entry) -> bool) {
    let oldest = all
        .iter()
        .filter(|(_, e)| of(e))
        .min_by_key(|(_, e)| e.opened)
        .map(|(id, _)| id.clone());
    if let Some(id) = oldest {
        all.remove(&id);
    }
}

fn token_error<T, E>(e: RequestTokenError<T, E>) -> Refused
where
    T: std::error::Error + 'static,
    E: openidconnect::ErrorResponse + 'static,
{
    match e {
        // Nơi đăng nhập từ chối: bị khóa, bị tắt, mã cũ.
        RequestTokenError::ServerResponse(_) => Refused::SignedOut,
        // Parse: không phải JSON, tức trang báo bảo trì của lớp đứng trước.
        RequestTokenError::Request(_)
        | RequestTokenError::Parse(_, _)
        | RequestTokenError::Other(_) => {
            log("nơi đăng nhập không trả lời", &e);
            Refused::Unavailable
        }
    }
}
