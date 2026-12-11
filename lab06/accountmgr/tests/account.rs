use std::path::Path;

use accountmgr::Account;

#[test]
fn test_parse_valid_invalid() {
  assert!("alice:pass123".parse::<Account>().is_ok());
  assert!("".parse::<Account>().is_err());
  assert!("missing_separator".parse::<Account>().is_err());
}

#[test]
fn test_from_file() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/accounts.txt");
  let accounts = Account::from_file(&path);
  assert_eq!(accounts.len(), 18239);
  assert_eq!(accounts.last().unwrap(), &Account::new("starla", "7u+ON5Ny"));
}

#[test]
fn test_strong_passwd_different() {
  let a = Account::with_strong_passwd("alice");
  let b = Account::with_strong_passwd("alice");
  assert_ne!(a, b);
}

#[test]
fn test_passwd_hash() {
  let a = Account::new("alice", "s3cr3t");
  let b = Account::new("bob", "s3cr3t");
  let c = Account::new("alice", "other");

  assert_eq!(a.passwd_hash().len(), 20);
  assert_eq!(a.passwd_hash(), b.passwd_hash());
  assert_ne!(a.passwd_hash(), c.passwd_hash());
}
