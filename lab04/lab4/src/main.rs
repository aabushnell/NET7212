use std::collections::HashSet;
use std::io::Write;

use eyre::Context;
use regex::Regex;
use reqwest::StatusCode;

fn get(url: &str) -> eyre::Result<String> {
  let resp = reqwest::blocking::get(url)?;
  match resp.status() {
    StatusCode::OK => Ok(resp.text()?),
    s => eyre::bail!("Wrong HTTP status code: {0}", s),
  }
}

fn extract_names(s: &str) -> HashSet<String> {
  let re = Regex::new(r#"\p{Uppercase}\p{Lowercase}+ \p{Uppercase}\p{Lowercase}+"#).unwrap();
  let mut matches = HashSet::new();
  for m in re.find_iter(s) {
    matches.insert(String::from(m.as_str()));
  }
  matches
}

fn names(url: &str) -> eyre::Result<HashSet<String>> {
  let text = get(url)
    .context(format!("Unable to fetch content of {url}"))?;
  Ok(extract_names(&text))
}

fn trending() -> eyre::Result<Vec<String>> {
  let h1 = names("https://www.mediapart.fr")?;
  let h2 = names("https://www.lemode.fr")?;

  Ok(h1.intersection(&h2)
    .map(|i| String::from(i.as_str()))
    .collect()
  )
}

fn write_to_disk(path: &str, data: Vec<String>) -> eyre::Result<()> {
  let mut f = std::fs::File::create(path)
    .context(format!("Unable to create file: {path}"))?;
  for ln in data {
    f.write_all(format!("{ln}\n").as_bytes())
      .context(format!("Error while writing to {path}"))?;
  }
  Ok(())
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;

  println!("Trending names:");
  let names = trending()?;
  for name in &names {
      println!("  - {name}");
  }
  write_to_disk("/trending.txt", names)?;
  Ok(())
}
