use yew::prelude::*;
use gloo::net::http::Request;
use gloo::storage::{LocalStorage, Storage};
use serde::Serialize;

pub struct AuthService;

impl AuthService {
    pub async fn login(username: &str, password: &str) -> Result<String, anyhow::Error> {
        let body = serde_json::json!({"username": username, "password": password});
        let resp = Request::post("/api/auth/login").
            header("Content-Type", "application/json").
            body(body.to_string()).
            send().await?;
        resp.json::<String>().await
    }

    pub fn set_token(token: &str) {
        LocalStorage::set("jwt", token).ok();
    }

    pub fn get_token() -> Option<String> {
        LocalStorage::get("jwt").ok()
    }
}
