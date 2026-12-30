//! Nói chuyện với nơi đăng nhập và giữ phiên. Mã đăng nhập do `openidconnect` kiểm, không tự viết.

use crate::{Access, Config};
use openidconnect::{
    AdditionalClaims, AuthorizationCode, Client, ClientId, ClientSecret, CsrfToken,
    EmptyExtraTokenFields, EndSessionUrl, EndpointMaybeSet, EndpointNotSet, EndpointSet, IdToken,
    IdTokenFields, IssuerUrl, LogoutRequest, Nonce, OAuth2TokenResponse, PkceCodeChallenge,
    PkceCodeVerifier, PostLogoutRedirectUrl, ProviderMetadataWithLogout, RedirectUrl, RefreshToken,
    RequestTokenError, Scope, StandardErrorResponse, StandardTokenResponse, TokenResponse,
    core::{
        CoreAuthDisplay, CoreAuthPrompt, CoreAuthenticationFlow, CoreErrorResponseType,
        CoreGenderClaim, CoreJsonWebKey, CoreJweContentEncryptionAlgorithm,
        CoreJwsSigningAlgorithm, CoreRevocableToken, CoreRevocationErrorResponse,
        CoreTokenIntrospectionResponse, CoreTokenType,
    },
    url::Url,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime},
};

const SESSIONS_MAX: usize = 20_000;
const META_MAX_AGE: i64 = 3600;
/// Mã không kiểm được thì đọc lại khóa, nhưng không dày hơn mức này.
const META_MIN_AGE: i64 = 30;
/// Nơi đăng nhập vừa không trả lời thì chờ chừng này giây mới hỏi lại, để trang không bị chậm theo.
const RETRY_AFTER: i64 = 15;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct GroupClaims {
    #[serde(default)]
    groups: Vec<String>,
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

struct Session {
    user: User,
    refresh: Option<RefreshToken>,
    id_token: Token,
    /// Nhóm quyền đã được một mã còn hạn tới lúc này xác nhận.
    checked_until: i64,
    retry_at: i64,
    ends_at: i64,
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

struct Inner {
    config: Config,
    http: reqwest::Client,
    issuer: IssuerUrl,
    redirect: RedirectUrl,
    home: Url,
    oidc: tokio::sync::Mutex<Cache>,
    sessions: Mutex<HashMap<String, Arc<tokio::sync::Mutex<Session>>>>,
}

/// Nối trang với nơi đăng nhập. Sao chép rẻ, các bản dùng chung phiên.
#[derive(Clone)]
pub struct Qid(Arc<Inner>);

/// Một lượt đăng nhập đang dở, nằm trong cookie của trình duyệt đã bắt đầu nó.
pub struct Started {
    pub url: String,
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
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self(Arc::new(Inner {
            config,
            http,
            issuer,
            redirect,
            home,
            oidc: tokio::sync::Mutex::default(),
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
                Err(()) => c.failed_at = now,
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

    pub async fn begin(&self, ask: Ask) -> Result<Started, Refused> {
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
        Ok(Started {
            url: url.to_string(),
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
        let session = Session {
            user,
            refresh: tokens.refresh_token().cloned(),
            id_token,
            checked_until,
            retry_at: 0,
            ends_at: now().saturating_add(self.session_seconds()),
        };
        let id = CsrfToken::new_random_len(32).into_secret();
        let mut all = self.sessions();
        if all.len() >= SESSIONS_MAX {
            all.retain(|_, s| s.try_lock().map_or(true, |s| s.ends_at > now()));
        }
        // Vẫn đầy: bỏ phiên cũ nhất, để người đến sau không bị khóa ngoài.
        if all.len() >= SESSIONS_MAX {
            let age =
                |s: &tokio::sync::Mutex<Session>| s.try_lock().map_or(i64::MAX, |s| s.ends_at);
            let oldest = all.iter().min_by_key(|(_, s)| age(s));
            if let Some(id) = oldest.map(|(id, _)| id.clone()) {
                eprintln!("qid: quá nhiều phiên, bỏ phiên cũ nhất");
                all.remove(&id);
            }
        }
        all.insert(id.clone(), Arc::new(tokio::sync::Mutex::new(session)));
        Ok(id)
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<String, Arc<tokio::sync::Mutex<Session>>>> {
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
            let groups = &claims.additional_claims().groups;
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
        let entry = self.sessions().get(id).cloned();
        let entry = entry.ok_or(Refused::SignedOut)?;
        let mut s = entry.lock().await;
        let now = now();
        if s.ends_at <= now {
            self.end(id);
            return Err(Refused::SignedOut);
        }
        if s.checked_until > now {
            return Ok(s.user.clone());
        }
        if s.retry_at <= now {
            match self.recheck(&mut s).await {
                Ok(()) => return Ok(s.user.clone()),
                Err(Refused::Unavailable) => s.retry_at = now + RETRY_AFTER,
                Err(e) => {
                    self.end(id);
                    return Err(e);
                }
            }
        }
        let grace = i64::try_from(self.0.config.offline_grace.as_secs()).unwrap_or(i64::MAX);
        if self.open_by_default() && now < s.checked_until.saturating_add(grace) {
            return Ok(User {
                groups: None,
                ..s.user.clone()
            });
        }
        Err(Refused::Unavailable)
    }

    async fn recheck(&self, s: &mut Session) -> Result<(), Refused> {
        let refresh = s.refresh.clone().ok_or(Refused::SignedOut)?;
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
        let token = entry.lock().await.id_token.clone();
        let oidc = self.oidc(META_MAX_AGE).await.ok()?;
        let request = LogoutRequest::from(oidc.end_session.clone()?)
            .set_id_token_hint(&token)
            .set_post_logout_redirect_uri(PostLogoutRedirectUrl::from_url(self.0.home.clone()));
        Some(request.http_get_url().to_string())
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
