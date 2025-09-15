use axum::{
    extract::{State, Query},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::fs;
use scraper::{Html as ScraperHtml, Selector};

#[derive(Default)]
struct AppState {
    index: Mutex<HashMap<String, String>>,
}

#[derive(Deserialize)]
struct IndexRequest {
    url: String,
}

#[derive(Deserialize)]
struct SearchRequest {
    query: String,
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState::default());

    // Serve static files (frontend)
    let static_files = axum::routing::get_service(
        tower_http::services::ServeDir::new("static")
    ).handle_error(|_| async { (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Static file error") });

    let app = Router::new()
        .route("/", get(index_html))
        .route("/api/index", post(index_url))
        .route("/api/search", get(search))
        .nest_service("/static", static_files)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("Open http://localhost:8080 in your browser");
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn index_html() -> impl IntoResponse {
    let html = fs::read_to_string("static/index.html").await.unwrap_or_else(|_| "Missing index.html".to_string());
    Html(html)
}

async fn index_url(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IndexRequest>,
) -> impl IntoResponse {
    let url = payload.url;
    let client = reqwest::blocking::Client::new();
    let resp = client.get(&url).send();
    let Ok(resp) = resp else {
        return Json(serde_json::json!({"status": "error", "message": "Failed to fetch URL"}));
    };
    let Ok(body) = resp.text() else {
        return Json(serde_json::json!({"status": "error", "message": "Failed to read body"}));
    };
    let document = ScraperHtml::parse_document(&body);
    let selector = Selector::parse("body").unwrap();
    let content = document
        .select(&selector)
        .next()
        .map(|el| el.text().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();

    let mut index = state.index.lock().unwrap();
    index.insert(url.clone(), content);
    Json(serde_json::json!({"status": "ok", "message": format!("Indexed: {}", url)}))
}

async fn search(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchRequest>,
) -> impl IntoResponse {
    let index = state.index.lock().unwrap();
    let results: Vec<String> = index
        .iter()
        .filter(|(_, content)| content.contains(&params.query))
        .map(|(url, _)| url.clone())
        .collect();
    Json(results)
}