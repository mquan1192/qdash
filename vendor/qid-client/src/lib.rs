//! Nối một trang axum vào nơi đăng nhập chung: đăng nhập, phiên, tự vào khi đã đăng nhập ở trang
//! khác, xin mã mới, kiểm nhóm quyền, đăng xuất.
//!
//! ```no_run
//! use axum::{Router, routing::get};
//! use qid_client::{Access, Config, Qid, User};
//!
//! # fn main() -> Result<(), String> {
//! let qid = Qid::new(Config::from_env("qlaw", Access::OpenByDefault)?)?;
//! let app: Router = Router::new()
//!     .route("/da-luu", get(async |user: User| format!("Của {}", user.email)))
//!     .with_state(qid.clone())
//!     .merge(qid.routes());
//! # Ok(()) }
//! ```
//!
//! `Qid::routes` thêm `/auth/login`, `/auth/callback`, `/auth/silent-done`, `/auth/logout`, `/auth/qid.js`,
//! `/api/me`.
//! Lấy [`User`] trong handler là đã kiểm phiên; với POST, PUT, DELETE còn kiểm yêu cầu đến từ chính
//! trang này. Trang có `State` riêng thì cài `FromRef` để lấy [`Qid`] ra.
//!
//! Phiên giữ trong RAM. Trang khởi động lại thì người đang đăng nhập tự vào lại, không phải bấm.
//!
//! Không chứa gì riêng của máy nhà: mã này được chép sang repo công khai.

mod config;
mod session;
mod web;

pub use config::{Config, station_on};
pub use session::{Ask, Qid, Refused, SESSIONS_PER_PERSON, Started, User, Way};
pub use web::{login_url, silent_login_url, sso_cookie};

/// Loại trang theo `docs/02-KIEN-TRUC.md`, mục "Nhóm quyền".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Đăng ký là vào được; có nhóm `block:<id>` thì bị chặn.
    OpenByDefault,
    /// Chỉ vào được khi có nhóm `app:<id>`.
    ClosedByDefault,
}

impl Access {
    /// Tên nhóm quyết định quyền vào trang `site`.
    pub fn group(self, site: &str) -> String {
        match self {
            Self::OpenByDefault => format!("block:{site}"),
            Self::ClosedByDefault => format!("app:{site}"),
        }
    }

    /// Người có các nhóm `groups` có vào được trang `site` không. So khớp cả tên nhóm.
    pub fn allows<S: AsRef<str>>(self, site: &str, groups: &[S]) -> bool {
        let wanted = self.group(site);
        let has = groups.iter().any(|g| g.as_ref() == wanted);
        match self {
            Self::OpenByDefault => !has,
            Self::ClosedByDefault => has,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Access::{ClosedByDefault, OpenByDefault};

    #[test]
    fn new_user_gets_the_default_of_each_kind() {
        let none: [&str; 0] = [];
        assert!(OpenByDefault.allows("qlaw", &none));
        assert!(!ClosedByDefault.allows("qtask", &none));
    }

    #[test]
    fn group_flips_the_default() {
        assert!(!OpenByDefault.allows("qlaw", &["block:qlaw"]));
        assert!(ClosedByDefault.allows("qtask", &["app:qtask"]));
    }

    #[test]
    fn only_the_exact_group_counts() {
        assert!(!ClosedByDefault.allows("qtask", &["app:qtask2", "app:", "block:qtask"]));
        assert!(OpenByDefault.allows("qlaw", &["block:qlaw2", "app:qlaw"]));
    }
}
