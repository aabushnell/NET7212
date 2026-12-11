use std::io::{BufRead, BufReader};
use std::path::Path;
use std::str::FromStr;
use std::fs::File;

use sha1::{Sha1, Digest};
use rand::distr::{Alphanumeric, SampleString};

/// A user account consisting of a public username and a private password.
///
/// Accounts can be created directly with [`Account::new`] providing
/// the desired username and password, via [`Account::with_strong_passwd`]
/// which takes only a username and gives a random strong password,
/// or parsed from a string in format `"username:password"` via the
/// [`FromStr`] trait.
#[derive(Debug, PartialEq)]
pub struct Account {
  /// The account's username.
  pub username: String,
  password: String,
}

impl Account {
  /// Creates a new [`Account`] with the provided `username` and `password`.
  ///
  /// # Examples
  ///
  /// ```
  /// use accountmgr::Account;
  ///
  /// let acc = Account::new("alice", "s3cr3t");
  /// assert_eq!(acc.username, "alice");
  /// ```
  pub fn new(username: &str, password: &str) -> Self {
    Self {
      username: username.to_owned(),
      password: password.to_owned(),
    }
  }

  /// Creates multiple accounts from a text file `filename`.
  /// Each line of the file should contain a `"username:password"`
  /// string corresponding to a single account.
  ///
  /// # Panics
  ///
  /// Panics if the file cannot be opened, cannot be read, or contains a
  /// malformed line.
  ///
  /// # Examples
  ///
  /// ```no_run
  /// use std::path::Path;
  /// use accountmgr::Account;
  ///
  /// let accounts = Account::from_file(Path::new("accounts.txt"));
  /// assert!(!accounts.is_empty());
  /// ```
  pub fn from_file(filename: &Path) -> Vec<Self> {
    let f = File::open(filename).unwrap();
    BufReader::new(f)
      .lines()
      .map(|ln| ln.unwrap().parse::<Self>().unwrap())
      .collect()
  }

  /// Creates a new [`Account`] with a randomly generated16-character
  /// alphanumeric password. The `username` must be provided.
  ///
  /// # Examples
  ///
  /// ```
  /// use accountmgr::Account;
  ///
  /// let a = Account::with_strong_passwd("alice");
  /// let b = Account::with_strong_passwd("alice");
  /// assert_eq!(a.username, "alice");
  /// assert_ne!(a, b);
  /// ```
  pub fn with_strong_passwd(username: &str) -> Self {
    let password =
      Alphanumeric.sample_string(&mut rand::rng(), 16);
    Self {
      username: username.to_owned(),
      password,
    }
  }

  /// Returns the 20-byte SHA-1 digest of the account's password.
  ///
  /// # Examples
  ///
  /// ```
  /// use accountmgr::Account;
  ///
  /// let acc = Account::new("alice", "s3cr3t");
  /// let hash = acc.passwd_hash();
  /// assert_eq!(hash.len(), 20);
  /// assert_eq!(hash, Account::new("bob", "s3cr3t").passwd_hash());
  /// ```
  pub fn passwd_hash(&self) -> Vec<u8> {
    Sha1::digest(&self.password).to_vec()
  }
}

/// Error returned when parsing an [`Account`] from a string fails.
#[derive(Debug, PartialEq, Eq)]
pub struct ParseAccountError;

impl FromStr for Account {
  type Err = ParseAccountError;

  /// Creates an [`Account`] directly from a `"username:password"` string.
  ///
  /// Returns `Err(ParseAccountError)` if the input is empty or
  /// does not contain a `':'` separator.
  ///
  /// # Examples
  ///
  /// ```
  /// use accountmgr::Account;
  ///
  /// // Well-formed account string
  /// let acc: Account = "alice:s3cr3t".parse().unwrap();
  /// assert_eq!(acc, Account::new("alice", "s3cr3t"));
  ///
  /// // Empty string fails
  /// assert!("".parse::<Account>().is_err());
  ///
  /// // Missing colon separator fails
  /// assert!("alice".parse::<Account>().is_err());
  /// ```
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let (username, password) = s
      .split_once(':')
      .ok_or(ParseAccountError)?;
    if username.is_empty() || password.is_empty() {
      return Err(ParseAccountError);
    }
    Ok(Account::new(username, password))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_private_fields() {
    let acc = Account::new("alice", "s3cr3t");
    assert_eq!(acc.username, "alice");
    assert_eq!(acc.password, "s3cr3t");
  }

  #[test]
  fn test_strong_passwd() {
    let a = Account::with_strong_passwd("alice");
    let b = Account::with_strong_passwd("alice");

    assert_eq!(a.username, "alice");
    assert_eq!(a.password.len(), 16);
    assert!(a.password.chars().all(|c| c.is_ascii_alphanumeric()));
    assert_ne!(a.password, b.password);
  }

  #[test]
  fn test_parse_private_fields() {
    let acc: Account = "bob:hunter2".parse().unwrap();
    assert_eq!(acc.username, "bob");
    assert_eq!(acc.password, "hunter2");
  }

  #[test]
  fn test_empty_string() {
    let res1 = ":1234".parse::<Account>();
    assert_eq!(res1, Err(ParseAccountError));
    let res2 = "bob:".parse::<Account>();
    assert_eq!(res2, Err(ParseAccountError));
    let res3 = ":".parse::<Account>();
    assert_eq!(res3, Err(ParseAccountError));
  }

  proptest::proptest! {
    #[test]
    fn test_new_account(s in r"[a-z]+:[a-z]+") {
      let _: Account = s.parse().unwrap();
    }
  }
}
