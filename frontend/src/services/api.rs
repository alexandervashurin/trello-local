use yew::prelude::*;
use gloo::net::http::Request;
use serde::Deserialize;

pub async fn get_boards() -> Result<Vec<Board>, anyhow::Error> {
    let res = Request::get("/api/boards").send().await?;
    Ok(res.json::<Vec<Board>>().await?)
}

#[derive(Deserialize, Debug, Clone)]
pub struct Board {
    pub id: String,
    pub title: String,
    // остальные поля
}
