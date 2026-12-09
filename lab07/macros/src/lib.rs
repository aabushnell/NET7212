use std::collections::HashMap;

use english_numbers::Formatting;
use proc_macro::TokenStream;
use proc_macro2::{Group, Literal, TokenTree};
use quote::ToTokens;
use syn::visit_mut::{self, VisitMut};
use syn::{BinOp, Expr, Item, LitInt, Token, parse_macro_input, parse_quote};
use syn::parse::{Parse, ParseStream};

#[derive(Debug, PartialEq)]
struct Bounds {
  low: i64,
  high: i64,
}

impl Parse for Bounds {
  fn parse(input: ParseStream) -> syn::Result<Self> {
    let low = input.parse::<LitInt>()?
      .base10_parse::<i64>()?;

    let lookahead = input.lookahead1();
    let incl = if lookahead.peek(Token![..=]) {
      input.parse::<Token![..=]>()?;
      true
    } else if lookahead.peek(Token![..]) {
      input.parse::<Token![..]>()?;
      false
    } else {
      return Err(lookahead.error());
    };

    let mut high = input.parse::<LitInt>()?
      .base10_parse::<i64>()?;
    if !incl {
      high -= 1;
    }

    Ok(Self { low, high })
  }
}

struct Translate {
  dict: HashMap<String, i64>
}

impl Translate {
  pub fn new(bounds: Bounds) -> Self {
    let fmt = Formatting {
      spaces: true,
      ..Formatting::none()
    };

    let dict = (bounds.low..=bounds.high)
      .map(|n| (
        format!("\"{}\"", english_numbers::convert(n, fmt)),
        n
      ))
      .collect();

    Self { dict }
  }

  fn substitute_tokens(
    &self,
    stream: proc_macro2::TokenStream
  ) -> proc_macro2::TokenStream {
    stream.into_iter()
      .map(|tree| match tree {
        TokenTree::Group(g) => {
          let subst_stream = self.substitute_tokens(g.stream());
          TokenTree::Group(
            Group::new(g.delimiter(), subst_stream)
          )
        },
        TokenTree::Literal(lit) => {
          if let Some(n) = self.dict.get(&lit.to_string()) {
            let french = french_numbers::french_number(n);
            TokenTree::Literal(Literal::string(&french))
          } else {
            TokenTree::Literal(lit)
          }
        },
        other => other,
      })
      .collect()
  }
}

#[proc_macro_attribute]
pub fn translate(args: TokenStream, item: TokenStream) -> TokenStream {
  let bounds = if !args.is_empty() {
    parse_macro_input!(args as Bounds)
  } else {
    Bounds { low: 0, high: 100 }
  };

  let trans = Translate::new(bounds);
  trans.substitute_tokens(item.into()).into()
}

struct Pipe;

impl VisitMut for Pipe {
  fn visit_expr_mut(&mut self, expr: &mut Expr) {
    visit_mut::visit_expr_mut(self, expr);

    if let Expr::Binary(bin) = expr
        && matches!(bin.op, BinOp::BitOr(_)) {
      let left = &bin.left;
      match &*bin.right {
        Expr::Path(right) => {
          *expr = parse_quote!(#right(#left));
        }
        Expr::Call(call) => {
          let mut new_call = call.clone();
          new_call.args.insert(0, (**left).clone());
          *expr = Expr::Call(new_call);
        }
        _ => {}
      }
    }
  }
}

#[proc_macro_attribute]
pub fn pipe(_: TokenStream, item: TokenStream) -> TokenStream {
  let mut item = parse_macro_input!(item as Item);
  Pipe.visit_item_mut(&mut item);
  item.into_token_stream().into()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_exclusive_range() {
    let b = syn::parse_str::<Bounds>("0..10").unwrap();
    assert_eq!(b, Bounds { low: 0, high: 9 });
  }

  #[test]
  fn parses_inclusive_range() {
    let b = syn::parse_str::<Bounds>("0..=10").unwrap();
    assert_eq!(b, Bounds { low: 0, high: 10 });
  }

  #[test]
  fn parses_negative_bounds() {
    let b = syn::parse_str::<Bounds>("-10..=-5").unwrap();
    assert_eq!(b, Bounds { low: -10, high: -5 });

    let b = syn::parse_str::<Bounds>("-10..5").unwrap();
    assert_eq!(b, Bounds { low: -10, high: 4 });
  }

  #[test]
  fn rejects_invalid_bounds() {
    assert!(syn::parse_str::<Bounds>("10").is_err());
    assert!(syn::parse_str::<Bounds>("..10").is_err());
    assert!(syn::parse_str::<Bounds>("10..").is_err());
    assert!(syn::parse_str::<Bounds>("x").is_err());
    assert!(syn::parse_str::<Bounds>("1..2..3").is_err());
  }
}
