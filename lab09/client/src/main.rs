use std::iter;
use std::time::Instant;

use futures::future;
use reqwest::Client;

async fn retrieve(client: &Client, language: &str) -> eyre::Result<usize> {
  Ok(client
    .get(format!("https://net7212.rfc1149.net/wikipedia/{language}"))
    .send().await?
    .error_for_status()?
    .bytes().await?
    .len())
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
  color_eyre::install()?;
  let t0 = Instant::now();

  let langs: Vec<String> = std::env::args()
    .skip(1)
    .collect();

  let cl = Client::new();
  let futures = langs
    .iter()
    .map(|lang| retrieve(&cl, lang));

  let resps = future::join_all(futures).await;

  for (lang, resp) in iter::zip(langs, resps) {
    let bytes = resp?;
    println!("[Client]: number of bytes for `{lang}`: {bytes}");
  }

  println!("");
  println!("  > elapsed: {:.3?}", t0.elapsed());
  Ok(())
}
