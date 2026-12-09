use macros::translate;

macro_rules! str {
  ($a:expr, $b:expr) => {
    concat!($a, $b)
  };
}

#[test]
#[translate]
fn translates_numbers() {
  assert_eq!("zéro", "zero");
  assert_eq!("trois", "three");
  assert_eq!("quarante-deux", "forty two");
  assert_eq!("soixante-et-onze", "seventy one");
  assert_eq!("cent", "one hundred");
}

#[test]
#[translate]
fn translates_inside() {
  let val = {
    let inner = "twenty";
    format!("val = {}", inner)
  };
  assert_eq!(val, "val = vingt");
}

#[test]
#[translate]
fn does_not_translate() {
  assert_eq!(str!("one h", "undred and one"), "one hundred and one");
  assert_eq!(str!("hel", "lo"), "hello");
  assert_eq!(str!("thr", "ee"), r#"three"#);
}

#[test]
#[translate(-10..=10)]
fn translates_negative_bounds() {
  assert_eq!("moins dix", "negative ten");
  assert_eq!("dix", "ten");
  assert_eq!(str!("neg", "ative eleven"), "negative eleven");
  assert_eq!(str!("ele", "ven"), "eleven");
}

#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
