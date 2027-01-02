//! Đường dẫn, cookie và phần lấy người đăng nhập trong handler.

use crate::{
    Qid, Refused, User,
    session::{Ask, Started, Way},
};
use axum::{
    Json, Router,
    extract::{FromRef, FromRequestParts, OptionalFromRequestParts, Query, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header, request::Parts},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use openidconnect::url::form_urlencoded;
use serde::Deserialize;
use serde_json::json;

const SESSION: &str = "__Host-qid_session";
/// Đừng tự hỏi nữa: vừa đăng xuất, bị tắt ở trang này, hoặc hỏi mà không được.
const REST: &str = "__Host-sso_nghi";
/// Báo cho các trang khác biết nên thử tự vào. Không chứng minh gì, không cấp quyền gì.
const SSO: &str = "qid_sso";
const SSO_DOMAIN: &str = "qhome.cloud";
/// Bằng tuổi tối đa của phiên ở nơi đăng nhập.
const SSO_MAX_AGE: i64 = 14 * 24 * 3600;
const LOGIN_MAX_AGE: i64 = 600;
const REST_MAX_AGE: i64 = 3600;
/// Lượt tự hỏi chưa có kết quả thì nghỉ chừng này.
const REST_SHORT: i64 = 600;
/// Cả trang vừa hỏi xong và không có phiên. Thường thì xóa `SSO` là đủ, nhưng trang khác cùng tên miền gốc
/// có thể đặt một `SSO` ở `Path` khác mà lệnh xóa không trúng; dấu nghỉ này không cho lặp.
const REST_ASKED: i64 = 60;
const NEXT_MAX: usize = 1500;
const JS: &str = include_str!("qid.js");
const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const REFRESH: HeaderName = HeaderName::from_static("refresh");

impl Qid {
    /// `/auth/login`, `/auth/callback`, `/auth/silent-done`, `/auth/logout`, `/auth/qid.js`, `/api/me`.
    pub fn routes<S>(&self) -> Router<S> {
        Router::new()
            .route("/auth/login", get(login))
            .route("/auth/callback", get(callback))
            .route("/auth/silent-done", get(async || silent_done(Vec::new())))
            .route("/auth/logout", post(logout))
            .route("/auth/qid.js", get(script))
            .route("/api/me", get(me))
            .with_state(self.clone())
    }

    /// Người đăng nhập của một yêu cầu, khi không dùng được [`User`] làm tham số của handler.
    pub async fn user(&self, headers: &HeaderMap) -> Result<User, Refused> {
        match cookie(headers, SESSION) {
            Some(id) => self.session(id).await,
            None => Err(Refused::SignedOut),
        }
    }

    /// Yêu cầu có đến từ chính trang này không. Cookie `SameSite=Lax` không chặn được trang khác
    /// cùng `qhome.cloud`, nên mọi yêu cầu ghi phải qua đây; tham số [`User`] tự kiểm.
    pub fn same_origin(&self, headers: &HeaderMap) -> bool {
        let get = |n: HeaderName| headers.get(n).and_then(|v| v.to_str().ok());
        match get(header::ORIGIN) {
            Some(o) => o == self.home().origin().ascii_serialization(),
            None => get(SEC_FETCH_SITE) == Some("same-origin"),
        }
    }

    /// Chỉ nhận đường dẫn trong chính trang, và viết lại thành ASCII để đặt vào `Location`.
    fn safe_next(&self, next: &str) -> String {
        let home = self.home();
        let inside = |u: &openidconnect::url::Url| {
            u.origin() == home.origin()
                && !u.path().starts_with("//")
                && !u.path().starts_with("/auth/")
        };
        Some(next)
            .filter(|n| n.starts_with('/'))
            .and_then(|n| home.join(n).ok())
            .filter(inside)
            .map(|u| u.as_str()[home.as_str().len() - 1..].to_owned())
            .filter(|n| n.len() <= NEXT_MAX)
            .unwrap_or_else(|| "/".to_owned())
    }

    /// Người xem chưa vào trang này nhưng có thể còn phiên ở nơi đăng nhập, và chưa hỏi gần đây.
    pub fn worth_asking(&self, headers: &HeaderMap) -> bool {
        self.open_by_default()
            && cookie(headers, SSO) == Some("1")
            && cookie(headers, REST).is_none()
    }

    async fn check(&self, parts: &Parts) -> Result<User, Refused> {
        let reads = matches!(parts.method, Method::GET | Method::HEAD | Method::OPTIONS);
        if !reads && !self.same_origin(&parts.headers) {
            return Err(Refused::CrossSite);
        }
        self.user(&parts.headers).await
    }
}

/// Địa chỉ của nút Đăng nhập, xong thì về `next`. Đặt thẳng vào HTML được: chỉ còn chữ, số và `%`.
pub fn login_url(next: &str) -> String {
    let next: String = form_urlencoded::byte_serialize(next.as_bytes()).collect();
    format!("/auth/login?next={next}")
}

/// Như [`login_url`] nhưng chỉ dùng phiên có sẵn ở nơi đăng nhập: không có thì về `next` mà không hỏi gì.
/// Chỉ đưa người xem tới đây khi [`Qid::worth_asking`], không thì thành vòng lặp.
pub fn silent_login_url(next: &str) -> String {
    format!("{}&im=top", login_url(next))
}

/// Chưa đăng nhập: mở trang thì được đưa đi đăng nhập, gọi API thì nhận 401.
impl<S> FromRequestParts<S> for User
where
    S: Send + Sync,
    Qid: FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Response> {
        let why = match Qid::from_ref(state).check(parts).await {
            Ok(user) => return Ok(user),
            Err(why) => why,
        };
        let opens_page = parts.method == Method::GET
            && parts
                .headers
                .get("sec-fetch-mode")
                .is_none_or(|v| v.as_bytes() == b"navigate");
        if !opens_page {
            return Err(why.into_response());
        }
        Err(if why == Refused::SignedOut {
            let next = parts.uri.path_and_query().map_or("/", |p| p.as_str());
            reply(Redirect::to(&login_url(next)), Vec::new())
        } else {
            // Liên kết rỗng là chính địa chỉ đang mở.
            refused_page(&why, "", Vec::new())
        })
    }
}

/// `Option<User>`: `None` là khách. Yêu cầu ghi từ trang khác vẫn bị từ chối.
impl<S> OptionalFromRequestParts<S> for User
where
    S: Send + Sync,
    Qid: FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Option<Self>, Response> {
        match Qid::from_ref(state).check(parts).await {
            Ok(user) => Ok(Some(user)),
            Err(Refused::CrossSite) => Err(Refused::CrossSite.into_response()),
            Err(_) => Ok(None),
        }
    }
}

/// Câu trả lời JSON cho API.
impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::SignedOut => (StatusCode::UNAUTHORIZED, "signed_out"),
            Self::Denied => (StatusCode::FORBIDDEN, "denied"),
            Self::CrossSite => (StatusCode::FORBIDDEN, "cross_site"),
            Self::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
        };
        reply((status, Json(json!({ "error": code }))), Vec::new())
    }
}

fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v)
}

/// `max_age` 0 là xóa.
fn set(name: &str, value: &str, max_age: i64) -> String {
    format!("{name}={value}; Path=/; Max-Age={max_age}; Secure; HttpOnly; SameSite=Lax")
}

/// Cookie báo hiệu "nên thử tự vào" cho các trang QHome; `false` là xóa.
pub fn sso_cookie(signed_in: bool) -> String {
    let (value, max_age) = if signed_in {
        ("1", SSO_MAX_AGE)
    } else {
        ("", 0)
    };
    format!("{}; Domain={SSO_DOMAIN}", set(SSO, value, max_age))
}

fn reply(res: impl IntoResponse, cookies: Vec<String>) -> Response {
    let mut res = res.into_response();
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    for c in cookies {
        match HeaderValue::from_str(&c) {
            Ok(v) => drop(h.append(header::SET_COOKIE, v)),
            Err(_) => eprintln!("qid: cookie không hợp lệ"),
        }
    }
    res
}

/// `links`: địa chỉ (đã an toàn để đặt vào HTML) và chữ.
fn page(status: StatusCode, text: &str, links: &[(&str, &str)], cookies: Vec<String>) -> Response {
    let links: String = links
        .iter()
        .map(|(link, label)| format!("<p><a href=\"{link}\">{label}</a></p>"))
        .collect();
    let html = format!(
        "<!doctype html><html lang=\"vi\"><meta charset=\"utf-8\"><meta name=\"viewport\" \
         content=\"width=device-width\"><meta name=\"color-scheme\" content=\"light dark\">\
         <title>{text}</title><p>{text}</p>{links}</html>"
    );
    let csp = [(header::CONTENT_SECURITY_POLICY, "default-src 'none'")];
    reply((status, csp, Html(html)), cookies)
}

/// `again`: địa chỉ của nút Thử lại.
fn refused_page(why: &Refused, again: &str, cookies: Vec<String>) -> Response {
    const HOME: (&str, &str) = ("/", "Về trang chủ");
    let (status, text, links): (_, _, &[_]) = match why {
        Refused::Denied => (
            StatusCode::FORBIDDEN,
            "Tài khoản này không được mở trang.",
            &[HOME],
        ),
        Refused::Unavailable => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Nơi đăng nhập chưa trả lời. Thử lại sau ít phút.",
            &[(again, "Thử lại"), HOME],
        ),
        Refused::SignedOut | Refused::CrossSite => (
            StatusCode::BAD_REQUEST,
            "Đăng nhập chưa xong. Nếu đang mở trong ứng dụng chat, mở lại bằng Chrome hoặc Safari.",
            &[("/auth/login", "Đăng nhập lại")],
        ),
    };
    page(status, text, links, cookies)
}

/// Một lượt sang nơi đăng nhập.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trip {
    ask: Ask,
    way: Way,
    /// Chạy trong khung ẩn của `qid.js`, nên kết thúc ở trang rỗng thay vì `next`.
    frame: bool,
}

impl Trip {
    const PERSON: Self = Self::new(Ask::Person, Way::Direct, false);
    /// Vị trí là số ghi trong cookie. Chỉ thêm ở cuối: lượt bắt đầu ở bản cũ có thể về ở bản mới.
    const ALL: [Self; 6] = [
        Self::PERSON,
        Self::new(Ask::Silent, Way::Direct, false),
        Self::new(Ask::Session, Way::Direct, false),
        Self::new(Ask::Silent, Way::Station, false),
        Self::new(Ask::Session, Way::Station, false),
        Self::new(Ask::Silent, Way::Station, true),
    ];

    const fn new(ask: Ask, way: Way, frame: bool) -> Self {
        Self { ask, way, frame }
    }

    fn code(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    fn silent(self) -> bool {
        self.ask == Ask::Silent
    }

    /// Hỏi ngầm xong, dù được hay không.
    fn done(self, next: &str, cookies: Vec<String>) -> Response {
        if self.frame {
            silent_done(cookies)
        } else {
            reply(Redirect::to(next), cookies)
        }
    }
}

/// Nơi khung ẩn dừng lại. Không nói kết quả ở đây: `qid.js` hỏi lại `/api/me`.
fn silent_done(cookies: Vec<String>) -> Response {
    let h = [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; frame-ancestors 'self'",
        ),
        (header::X_FRAME_OPTIONS, "SAMEORIGIN"),
    ];
    reply((h, Html("<!doctype html><title>QHome</title>")), cookies)
}

/// Sang `url` từ một trang của chính mình. `Sec-Fetch-Site` tính cả chuỗi chuyển hướng, nên người đến từ
/// dấu trang hay trang ngoài mà được chuyển thẳng thì trạm sẽ thấy là người lạ và từ chối.
fn hop(url: &str, cookies: Vec<String>) -> Response {
    let link = escape(url);
    // Chữ chỉ hiện khi trình duyệt không tự đi.
    let html = format!(
        "<!doctype html><html lang=\"vi\"><meta charset=\"utf-8\"><meta name=\"viewport\" \
         content=\"width=device-width\"><meta name=\"color-scheme\" content=\"light dark\">\
         <title>Đăng nhập</title><style>p{{opacity:0;animation:a 0s 2s forwards}}\
         @keyframes a{{to{{opacity:1}}}}</style><p><a href=\"{link}\">Tiếp tục đăng nhập</a></p></html>"
    );
    let csp = [(
        header::CONTENT_SECURITY_POLICY,
        "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'",
    )];
    let mut res = reply((csp, Html(html)), cookies);
    refresh(&mut res, url);
    res
}

fn escape(url: &str) -> String {
    url.replace('&', "&amp;").replace('"', "&quot;")
}

fn refresh(res: &mut Response, to: &str) {
    if let Ok(v) = HeaderValue::from_str(&format!("0; url={to}")) {
        res.headers_mut().insert(REFRESH, v);
    }
}

/// Lượt đăng nhập đang dở. Tên cookie theo `state`, để hai tab cùng đăng nhập không đè nhau.
struct Pending {
    trip: Trip,
    nonce: String,
    verifier: String,
    next: String,
}

fn login_cookie(state: &str) -> Option<String> {
    let head = state.get(..8)?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    head.bytes()
        .all(plain)
        .then(|| format!("__Host-qid_login_{head}"))
}

impl Pending {
    fn write(s: &Started, trip: Trip, next: &str) -> String {
        let next: String = form_urlencoded::byte_serialize(next.as_bytes()).collect();
        let code = trip.code();
        format!("{code}.{}.{}.{}.{next}", s.state, s.nonce, s.verifier)
    }

    fn read(headers: &HeaderMap, state: &str) -> Option<Self> {
        let mut parts = cookie(headers, &login_cookie(state)?)?.splitn(5, '.');
        let code = parts.next()?.parse::<usize>().unwrap_or(0);
        let trip = Trip::ALL.get(code).copied().unwrap_or(Trip::PERSON);
        if parts.next()? != state {
            return None;
        }
        let (nonce, verifier) = (parts.next()?.to_owned(), parts.next()?.to_owned());
        let next = format!("n={}", parts.next()?);
        let next = form_urlencoded::parse(next.as_bytes())
            .next()?
            .1
            .into_owned();
        Some(Self {
            trip,
            nonce,
            verifier,
            next,
        })
    }
}

#[derive(Deserialize)]
struct LoginQuery {
    next: Option<String>,
    im: Option<String>,
}

/// `im`: hỏi ngầm, không được thì thôi. `frame` là trong khung ẩn của `qid.js`, `top` là cả trang qua
/// trạm, `1` là cả trang và đi thẳng như các bản trước khi có trạm.
async fn login(
    State(qid): State<Qid>,
    headers: HeaderMap,
    Query(q): Query<LoginQuery>,
) -> Response {
    let next = qid.safe_next(q.next.as_deref().unwrap_or("/"));
    let im = q.im.as_deref().filter(|_| qid.open_by_default());
    let silent = matches!(im, Some("1" | "top" | "frame"));
    // Trình duyệt quá cũ không gửi header này, và trạm chỉ nhận yêu cầu có nó.
    let from = headers.get(SEC_FETCH_SITE).map(HeaderValue::as_bytes);
    let trip = Trip {
        ask: if silent {
            Ask::Silent
        } else if qid.has_hint() {
            Ask::Session
        } else {
            Ask::Person
        },
        way: if im == Some("1") || from.is_none() {
            Way::Direct
        } else {
            Way::Station
        },
        frame: im == Some("frame"),
    };
    let ours = matches!(from, Some(b"same-origin" | b"same-site"));
    if silent && (qid.user(&headers).await.is_ok() || (trip.frame && !ours)) {
        return trip.done(&next, Vec::new());
    }
    start(&qid, trip, ours, &next, Vec::new()).await
}

/// `ours`: cả chuỗi đưa tới đây đều ở trong QHome.
async fn start(
    qid: &Qid,
    trip: Trip,
    ours: bool,
    next: &str,
    mut cookies: Vec<String>,
) -> Response {
    match qid.begin(trip.ask, trip.way).await {
        // Trang của Rauthy không hiện được trong khung. Không đánh dấu gì, `qid.js` sẽ đi cả trang.
        Ok(s) if trip.frame && s.way == Way::Direct => silent_done(cookies),
        Ok(s) => {
            let trip = Trip { way: s.way, ..trip };
            let name = login_cookie(&s.state).unwrap_or_default();
            let value = Pending::write(&s, trip, next);
            cookies.push(set(&name, &value, LOGIN_MAX_AGE));
            // Đặt trước khi đi: nơi đăng nhập hỏng giữa chừng thì không có lượt về để đặt. Về được thì
            // `callback` xóa hoặc đặt lại. Trong khung thì không đặt: trang vẫn còn đó, mà đặt thì tab
            // khác mở cùng lúc không tự vào được.
            if trip.silent() && !trip.frame {
                cookies.push(set(REST, "1", REST_SHORT));
            }
            if s.way == Way::Station && !ours {
                return hop(&s.url, cookies);
            }
            reply(Redirect::to(&s.url), cookies)
        }
        Err(_) if trip.silent() => {
            cookies.push(set(REST, "1", REST_SHORT));
            trip.done(next, cookies)
        }
        Err(e) => refused_page(&e, &login_url(next), cookies),
    }
}

#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Mọi lối ra không tạo phiên đều đặt `REST` hoặc xóa `SSO`, để trang không tự hỏi vòng lặp. Trừ lúc trạm
/// trục trặc trong khung: `qid.js` đi cả trang đúng một lần, và lượt đó đặt `REST`.
async fn callback(
    State(qid): State<Qid>,
    headers: HeaderMap,
    Query(q): Query<CallbackQuery>,
) -> Response {
    let state = q.state.unwrap_or_default();
    let Some(p) = Pending::read(&headers, &state) else {
        // Bấm nút quay lại sau khi đã vào.
        if qid.user(&headers).await.is_ok() {
            return reply(Redirect::to("/"), Vec::new());
        }
        return refused_page(
            &Refused::SignedOut,
            "/auth/login",
            vec![set(REST, "1", REST_MAX_AGE)],
        );
    };
    let trip = p.trip;
    let next = qid.safe_next(&p.next);
    let mut cookies: Vec<String> = login_cookie(&state)
        .map(|n| set(&n, "", 0))
        .into_iter()
        .collect();
    // Tab khác vừa vào xong: giữ phiên đó.
    if trip.silent() && qid.user(&headers).await.is_ok() {
        return trip.done(&next, cookies);
    }
    if let Some(error) = q.error.as_deref() {
        if trip.way.failed(trip.ask, error) {
            if trip.frame {
                return silent_done(cookies);
            }
            let direct = Trip {
                way: Way::Direct,
                ..trip
            };
            return start(&qid, direct, true, &next, cookies).await;
        }
        if trip.ask == Ask::Session {
            return start(&qid, Trip::PERSON, true, &next, cookies).await;
        }
    }
    let result = match q.code {
        Some(code) => qid.finish(code, p.nonce, p.verifier).await,
        None => Err(Refused::SignedOut),
    };
    match result {
        Ok(id) => {
            if let Some(old) = cookie(&headers, SESSION) {
                qid.end(old);
            }
            cookies.push(set(SESSION, &id, qid.session_seconds()));
            if qid.open_by_default() {
                cookies.push(sso_cookie(true));
                cookies.push(set(REST, "", 0));
            }
            trip.done(&next, cookies)
        }
        Err(why) => {
            if trip.silent() && q.error.as_deref() == Some("login_required") {
                cookies.push(sso_cookie(false));
                // Khung ẩn thì không đặt: trang đứng yên nên không lặp, và đăng nhập ở trang khác xong là
                // quay lại đây vào được ngay.
                cookies.push(if trip.frame {
                    set(REST, "", 0)
                } else {
                    set(REST, "1", REST_ASKED)
                });
            } else {
                cookies.push(set(REST, "1", REST_MAX_AGE));
            }
            if trip.silent() {
                trip.done(&next, cookies)
            } else {
                refused_page(&why, &login_url(&next), cookies)
            }
        }
    }
}

/// Nút Đăng xuất là một form POST. Trả về trang có `Refresh`, không chuyển hướng: CSP
/// `form-action 'self'` của trang chặn form bị chuyển sang tên miền khác.
async fn logout(State(qid): State<Qid>, headers: HeaderMap) -> Response {
    if !qid.same_origin(&headers) {
        return Refused::CrossSite.into_response();
    }
    let away = match cookie(&headers, SESSION) {
        Some(id) => qid.sign_out(id).await,
        None => None,
    };
    let to = away.unwrap_or_else(|| "/".to_owned());
    let cookies = vec![
        set(SESSION, "", 0),
        sso_cookie(false),
        set(REST, "1", REST_MAX_AGE),
    ];
    let link = escape(&to);
    let mut res = page(
        StatusCode::OK,
        "Đang đăng xuất.",
        &[(link.as_str(), "Tiếp tục")],
        cookies,
    );
    refresh(&mut res, &to);
    res
}

async fn me(State(qid): State<Qid>, headers: HeaderMap) -> Response {
    let body = match qid.user(&headers).await {
        Ok(u) => json!({
            "signed_in": true, "email": u.email, "name": u.name,
            "sections": qid.open_sections(&u),
        }),
        Err(why) => {
            let ask = why == Refused::SignedOut && qid.worth_asking(&headers);
            let (try_sso, station) = if ask {
                qid.ready().await
            } else {
                (false, false)
            };
            // `frame`: hỏi được trong khung ẩn, trang không phải rời đi.
            let frame = try_sso && station && headers.contains_key(SEC_FETCH_SITE);
            json!({ "signed_in": false, "try_sso": try_sso, "frame": frame })
        }
    };
    reply(Json(body), Vec::new())
}

async fn script() -> Response {
    let h = [
        (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
        (header::CACHE_CONTROL, "public, max-age=3600"),
    ];
    (h, JS).into_response()
}
