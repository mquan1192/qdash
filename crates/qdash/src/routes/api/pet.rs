//! `/api/pet` and `/api/pet/export`: the zodiac pet of the signed-in person.
//! Mounted only while sign-in is on (`crate::account`).
//!
//! The `User` argument is the check: no session, no answer, and a write must
//! come from this very origin. Every answer is `no-store` and holds the data
//! of that person only. The birth year never gets here: the browser turns it
//! into a con giáp itself.

use std::io;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use qdash_data::pets::{Pet, Pets};
use qid_client::User;
use qplat_web::assets::NO_STORE;
use serde_json::json;

use super::SCHEMA;
use crate::account::Signed;
use crate::views::{Inputs, Moment, icons, occasion};

/// Far more than a sign and a name take.
const BODY_MAX: usize = 1024;

pub fn router(state: Signed) -> Router {
    Router::new()
        .route("/api/pet", get(read).put(write).delete(remove))
        .route("/api/pet/export", get(export))
        .layer(DefaultBodyLimit::max(BODY_MAX))
        .with_state(state)
}

/// `GET /api/pet`: the pet, or `null` before the egg hatched.
async fn read(user: User, State(state): State<Signed>) -> Response {
    match on_disk(&state, move |pets| pets.load(&user.sub)).await {
        Ok(pet) => answer(&state, pet.as_ref()),
        Err(r) => r,
    }
}

/// `PUT /api/pet`, body `{"sign": "ngo", "name": "Bống"}`.
async fn write(
    user: User,
    State(state): State<Signed>,
    body: Result<Json<Pet>, JsonRejection>,
) -> Response {
    let Some(pet) = body.ok().and_then(|Json(p)| p.checked()) else {
        return error(StatusCode::BAD_REQUEST, "bad_pet");
    };
    let saved = pet.clone();
    match on_disk(&state, move |pets| pets.save(&user.sub, saved)).await {
        Ok(()) => answer(&state, Some(&pet)),
        Err(r) => r,
    }
}

/// `DELETE /api/pet`: everything kept for this person, the copies included.
async fn remove(user: User, State(state): State<Signed>) -> Response {
    match on_disk(&state, move |pets| pets.remove(&user.sub)).await {
        Ok(()) => answer(&state, None),
        Err(r) => r,
    }
}

/// `GET /api/pet/export`: the same data as a file to keep.
async fn export(user: User, State(state): State<Signed>) -> Response {
    match on_disk(&state, move |pets| pets.load(&user.sub)).await {
        Ok(pet) => {
            let mut r = no_store(Json(json!({ "schema": SCHEMA, "pet": pet })));
            r.headers_mut().insert(
                CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"qhome-linh-thu.json\""),
            );
            r
        }
        Err(r) => r,
    }
}

async fn on_disk<T: Send + 'static>(
    state: &Signed,
    work: impl FnOnce(&Pets) -> io::Result<T> + Send + 'static,
) -> Result<T, Response> {
    let pets = Arc::clone(&state.account.pets);
    let done = tokio::task::spawn_blocking(move || work(&pets))
        .await
        .unwrap_or_else(|e| Err(io::Error::other(e)));
    done.map_err(|e| {
        log::error!("accounts: disk: {e}");
        error(StatusCode::INTERNAL_SERVER_ERROR, "disk")
    })
}

/// The pet with the drawings to load for it: the animal and what it wears
/// today.
fn answer(state: &Signed, pet: Option<&Pet>) -> Response {
    let app = &state.app;
    let art = pet
        .and_then(|p| icons::pet(&p.sign))
        .map(|f| app.assets.url(f));
    let config = app.config();
    let status = app.health.status();
    let sources = app.sources();
    let inputs = Inputs {
        config: &config,
        i18n: &app.i18n,
        assets: &app.assets,
        status: &status,
        sources: &sources,
        now: app.now(),
    };
    let wears = pet
        .and_then(|_| occasion::look(&inputs, &Moment::new(&config, inputs.now)))
        .and_then(|l| l.outfit())
        .map(|o| app.assets.url(&format!("art/acc-{}.svg", o.id())));
    no_store(Json(json!({
        "schema": SCHEMA,
        "pet": pet,
        "art": art,
        "wears": wears,
    })))
}

fn error(status: StatusCode, code: &str) -> Response {
    no_store((status, Json(json!({ "error": code }))))
}

fn no_store(r: impl IntoResponse) -> Response {
    let mut r = r.into_response();
    r.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static(NO_STORE));
    r
}
