use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

use axum::Extension;
use axum::Router;
use axum::http::HeaderMap;
use axum::routing;
use axum::extract::Path;

use reqwest::StatusCode;
use reqwest::Client;
use reqwest::Url;
use reqwest::header;

use tokio::time::{self, Duration};

type Cache = HashMap<String, (HeaderMap, axum::body::Bytes)>;

const MAX_CACHE_ENTRIES: usize = 200;

static APP_USER_AGENT: &str = concat!(
  env!("CARGO_PKG_NAME"),
  "/",
  env!("CARGO_PKG_VERSION"),
  " (*yoink*)"
);

async fn wikipedia(
  Extension(client): Extension<Client>,
  Extension(cache): Extension<Arc<RwLock<Cache>>>,
  Path(language): Path<String>
) -> Result<(StatusCode, HeaderMap, axum::body::Bytes), StatusCode> {
  let mut url = Url::parse(&format!(
    "https://en.wikipedia.org/api/rest_v1/page/html"
  )).map_err(|_| StatusCode::BAD_REQUEST)?;

  let title = format!("{language}_(programming_language)");
  url.path_segments_mut()
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .push(&title);

  { // `cache` critical-section
    let cache = cache.read().unwrap();
    if let Some((headers, body)) = cache.get(&title) {
      return Ok((
        StatusCode::OK,
        headers.clone(), /* HeaderMap */
        body.clone(), /* Bytes */
      ))
    }
  } // unlock

  let resp = client
    .get(url)
    .send().await
    .map_err(|_| StatusCode::BAD_GATEWAY)?;

  let status = resp.status();

  let mut headers = HeaderMap::new();
  if let Some(content) = resp.headers().get(header::CONTENT_TYPE) {
    headers.insert(header::CONTENT_TYPE, content.clone());
  }

  let body = resp
    .bytes().await
    .map_err(|_| StatusCode::BAD_GATEWAY)?;

  if status.is_success() {
    // `cache` response
    let mut cache = cache.write().unwrap();
    if cache.len() < MAX_CACHE_ENTRIES {
      cache.insert(title, (
        headers.clone(),
        body.clone()
      ));
    }
  } // unlock

  time::sleep(Duration::from_secs(2)).await;

  Ok((status, headers, body))
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {

  let client = Client::builder()
    .user_agent(APP_USER_AGENT)
    .build()?;

  let cache = Arc::new(RwLock::new(Cache::new()));

  let app = Router::new()
    .route("/wikipedia/{language}", routing::get(wikipedia))
    .layer(Extension(client))
    .layer(Extension(cache));

  let listener =
    tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
  axum::serve(listener, app).await.unwrap();

  Ok(())
}
