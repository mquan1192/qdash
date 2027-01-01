use crate::Access;
use std::time::Duration;

const DEFAULT_ISSUER: &str = "https://id.qhome.cloud/auth/v1/";

/// Cấu hình của trang. `client_secret` là bí mật, nên kiểu này không in ra được bằng `{:?}`.
#[derive(Clone)]
pub struct Config {
    /// Mã trang, ví dụ `qlaw`. Quyết định nhóm `block:<mã>` hoặc `app:<mã>`.
    pub site: String,
    pub access: Access,
    /// Các mục bật riêng từng người trong trang, ví dụ `health-thuoc`. Chỉ dùng cho `/api/me`; quyền
    /// thật kiểm bằng [`User::may`](crate::User::may).
    pub sections: Vec<String>,
    /// Đúng từng ký tự như nơi đăng nhập trả về, có dấu `/` ở cuối.
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
    /// `https://<trang>/auth/callback`.
    pub redirect_url: String,
    /// Mã nhà cung cấp Google, để đi thẳng tới Google.
    pub idp_hint: Option<String>,
    /// Hỏi ngầm qua trạm `/silent` của nơi đăng nhập, để trang của nó không hiện ra. Tắt, hoặc trạm không
    /// trả lời, thì đi thẳng tới nơi đăng nhập như trước.
    pub silent: bool,
    /// Trang bật sẵn giữ phiên bao lâu khi nơi đăng nhập không trả lời. Trang tắt sẵn chặn ngay.
    pub offline_grace: Duration,
    /// Phiên của trang sống bao lâu. Không quá tuổi của phiên ở nơi đăng nhập (14 ngày).
    pub session_max_age: Duration,
}

impl Config {
    /// Đọc `QID_CLIENT_ID`, `QID_CLIENT_SECRET`, `QID_REDIRECT_URL`; tùy chọn `QID_IDP_HINT`,
    /// `QID_ISSUER`, `QID_SILENT` ([`station_on`]).
    pub fn from_env(site: &str, access: Access) -> Result<Self, String> {
        Self::from_lookup(site, access, |k| std::env::var(k).ok())
    }

    pub fn from_lookup(
        site: &str,
        access: Access,
        get: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let get = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        let need = |k: &str| get(k).ok_or_else(|| format!("thiếu biến {k}"));
        Ok(Self {
            site: site.to_owned(),
            access,
            sections: Vec::new(),
            issuer: get("QID_ISSUER").unwrap_or_else(|| DEFAULT_ISSUER.to_owned()),
            client_id: need("QID_CLIENT_ID")?,
            client_secret: need("QID_CLIENT_SECRET")?,
            redirect_url: need("QID_REDIRECT_URL")?,
            idp_hint: get("QID_IDP_HINT"),
            silent: station_on(get("QID_SILENT").as_deref()),
            offline_grace: Duration::from_secs(24 * 3600),
            session_max_age: Duration::from_secs(14 * 24 * 3600),
        })
    }
}

/// Đọc `QID_SILENT`: bỏ trống hoặc `on` là dùng trạm, **mọi chữ khác đều là tắt**. Đây là công tắc bấm lúc
/// gấp, nên gõ `OFF`, `0` hay gõ sai thì phải tắt, và không được làm trang ngừng khởi động.
pub fn station_on(value: Option<&str>) -> bool {
    let v = value.unwrap_or_default().trim();
    v.is_empty() || v.eq_ignore_ascii_case("on")
}

#[cfg(test)]
mod tests {
    use super::station_on;

    #[test]
    fn only_on_or_nothing_uses_the_station() {
        for on in [None, Some(""), Some(" on "), Some("ON")] {
            assert!(station_on(on), "{on:?}");
        }
        for off in ["off", "OFF", "0", "false", "no", "of"] {
            assert!(!station_on(Some(off)), "{off}");
        }
    }
}
