use macros::translate;

#[translate(10)]
fn f1() {}

#[translate(..10)]
fn f2() {}

#[translate(10..)]
fn f3() {}

#[translate(x)]
fn f4() {}

fn main() {}
