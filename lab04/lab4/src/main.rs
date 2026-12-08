use std::collections::HashSet;
use std::io;

use regex::Regex;
use reqwest::StatusCode;

#[derive(Debug)]
enum Error {
  Reqwest(reqwest::Error),
  BadHttpResult(u16),
  IO(io::Error),
}

impl From<reqwest::Error> for Error {
  fn from(e: reqwest::Error) -> Self {
    Self::Reqwest(e)
  }
}

impl From<io::Error> for Error {
  fn from(e: io::Error) -> Self {
    Self::IO(e)
  }
}

fn get(url: &str) -> Result<String, Error> {
  let resp = reqwest::blocking::get(url)?;
  match resp.status() {
    StatusCode::OK => Ok(resp.text()?),
    s => Err(Error::BadHttpResult(s.as_u16())),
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

fn names(url: &str) -> Result<HashSet<String>, Error> {
  let text = get(url)?;
  Ok(extract_names(&text))
}

fn trending() -> Result<Vec<String>, Error> {
  let h1 = names("https://www.mediapart.fr")?;
  let h2 = names("https://www.lemonde.fr")?;

  Ok(h1.intersection(&h2)
    .map(|i| String::from(i.as_str()))
    .collect()
  )
}

fn write_to_disk(path: &str, data: Vec<String>) -> Result<(), io::Error> {
  let mut content = data.join("\n");
  content.push('\n');

  std::fs::write(path, content)?;
  Ok(())
}

fn main() -> Result<(), Error> {
  println!("Trending names:");
  let names = trending()?;
  for name in &names {
      println!("  - {name}");
  }
  write_to_disk("trending.txt", names)?;
  Ok(())
}
