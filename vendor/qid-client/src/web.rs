//! Đường dẫn, cookie và phần lấy người đăng nhập trong handler.

use crate::{
    Qid, Refused, User,
    session::{Ask, Started},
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
const NEXT_MAX: usize = 1500;
const JS: &str = include_str!("qid.js");

impl Qid {
    /// `/auth/login`, `/auth/callback`, `/auth/logout`, `/auth/qid.js`, `/api/me`.
    pub fn routes<S>(&self) -> Router<S> {
        Router::new()
            .route("/auth/login", get(login))
            .route("/auth/callback", get(callback))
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
            None => get(HeaderName::from_static("sec-fetch-site")) == Some("same-origin"),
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
            refused_page(&why, Vec::new())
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

fn page(status: StatusCode, text: &str, link: &str, label: &str, cookies: Vec<String>) -> Response {
    let html = format!(
        "<!doctype html><html lang=\"vi\"><meta charset=\"utf-8\"><meta name=\"viewport\" \
         content=\"width=device-width\"><meta name=\"color-scheme\" content=\"light dark\">\
         <title>{text}</title><p>{text}</p><p><a href=\"{link}\">{label}</a></p></html>"
    );
    let csp = [(header::CONTENT_SECURITY_POLICY, "default-src 'none'")];
    reply((status, csp, Html(html)), cookies)
}

fn refused_page(why: &Refused, cookies: Vec<String>) -> Response {
    let (status, text, link, label) = match why {
        Refused::Denied => (
            StatusCode::FORBIDDEN,
            "Tài khoản này không được mở trang.",
            "/",
            "Về trang chủ",
        ),
        Refused::Unavailable => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Nơi đăng nhập chưa trả lời. Thử lại sau ít phút.",
            "/",
            "Về trang chủ",
        ),
        Refused::SignedOut | Refused::CrossSite => (
            StatusCode::BAD_REQUEST,
            "Đăng nhập chưa xong. Nếu đang mở trong ứng dụng chat, mở lại bằng Chrome hoặc Safari.",
            "/auth/login",
            "Đăng nhập lại",
        ),
    };
    page(status, text, link, label, cookies)
}

/// Lượt đăng nhập đang dở. Tên cookie theo `state`, để hai tab cùng đăng nhập không đè nhau.
struct Pending {
    ask: Ask,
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
    fn write(s: &Started, ask: Ask, next: &str) -> String {
        let next: String = form_urlencoded::byte_serialize(next.as_bytes()).collect();
        let ask = match ask {
            Ask::Person => 0,
            Ask::Silent => 1,
            Ask::Session => 2,
        };
        format!("{ask}.{}.{}.{}.{next}", s.state, s.nonce, s.verifier)
    }

    fn read(headers: &HeaderMap, state: &str) -> Option<Self> {
        let mut parts = cookie(headers, &login_cookie(state)?)?.splitn(5, '.');
        let ask = match parts.next()? {
            "1" => Ask::Silent,
            "2" => Ask::Session,
            _ => Ask::Person,
        };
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
            ask,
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

async fn login(
    State(qid): State<Qid>,
    headers: HeaderMap,
    Query(q): Query<LoginQuery>,
) -> Response {
    let next = qid.safe_next(q.next.as_deref().unwrap_or("/"));
    let silent = qid.open_by_default() && q.im.as_deref() == Some("1");
    if silent && qid.user(&headers).await.is_ok() {
        return reply(Redirect::to(&next), Vec::new());
    }
    let ask = if silent {
        Ask::Silent
    } else if qid.has_hint() {
        Ask::Session
    } else {
        Ask::Person
    };
    start(&qid, ask, &next, Vec::new()).await
}

async fn start(qid: &Qid, ask: Ask, next: &str, mut cookies: Vec<String>) -> Response {
    match qid.begin(ask).await {
        Ok(s) => {
            let name = login_cookie(&s.state).unwrap_or_default();
            let value = Pending::write(&s, ask, next);
            cookies.push(set(&name, &value, LOGIN_MAX_AGE));
            // Đặt trước khi đi: nơi đăng nhập hỏng giữa chừng thì không có lượt về để đặt. Về được thì
            // `callback` xóa hoặc đặt lại.
            if ask == Ask::Silent {
                cookies.push(set(REST, "1", REST_SHORT));
            }
            reply(Redirect::to(&s.url), cookies)
        }
        Err(_) if ask == Ask::Silent => {
            cookies.push(set(REST, "1", REST_SHORT));
            reply(Redirect::to(next), cookies)
        }
        Err(e) => refused_page(&e, cookies),
    }
}

#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Mọi lối ra không tạo phiên đều đặt `REST` hoặc xóa `SSO`, để trang không tự hỏi vòng lặp.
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
        return refused_page(&Refused::SignedOut, vec![set(REST, "1", REST_MAX_AGE)]);
    };
    let next = qid.safe_next(&p.next);
    let mut cookies: Vec<String> = login_cookie(&state)
        .map(|n| set(&n, "", 0))
        .into_iter()
        .collect();
    if p.ask == Ask::Session && q.error.is_some() {
        return start(&qid, Ask::Person, &next, cookies).await;
    }
    let silent = p.ask == Ask::Silent;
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
            reply(Redirect::to(&next), cookies)
        }
        Err(why) => {
            if silent && q.error.as_deref() == Some("login_required") {
                cookies.push(sso_cookie(false));
                cookies.push(set(REST, "", 0));
            } else {
                cookies.push(set(REST, "1", REST_MAX_AGE));
            }
            if silent {
                reply(Redirect::to(&next), cookies)
            } else {
                refused_page(&why, cookies)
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
    let link = to.replace('&', "&amp;").replace('"', "&quot;");
    let mut res = page(
        StatusCode::OK,
        "Đang đăng xuất.",
        &link,
        "Tiếp tục",
        cookies,
    );
    if let Ok(v) = HeaderValue::from_str(&format!("0; url={to}")) {
        res.headers_mut()
            .insert(HeaderName::from_static("refresh"), v);
    }
    res
}

async fn me(State(qid): State<Qid>, headers: HeaderMap) -> Response {
    let body = match qid.user(&headers).await {
        Ok(u) => json!({
            "signed_in": true, "email": u.email, "name": u.name,
            "sections": qid.open_sections(&u),
        }),
        Err(why) => {
            let try_sso = why == Refused::SignedOut
                && qid.open_by_default()
                && cookie(&headers, SSO) == Some("1")
                && cookie(&headers, REST).is_none()
                && qid.answers().await;
            json!({ "signed_in": false, "try_sso": try_sso })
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
