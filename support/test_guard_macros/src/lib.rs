//! The attribute behind `#[test_guard::test]`.
//!
//! It lives in its own crate because procedural macros must. Use it through the `test_guard` crate.

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// Marks a function as a test whose whole body must finish within the time limit of `test_guard::bounded`.
///
/// It behaves like `#[test]`: the body is moved into a closure that runs on its own thread, so a
/// wrong solution with an endless loop makes the test fail instead of hanging. The original tokens
/// of the body are kept, so the line numbers of failed assertions still point to the test.
#[proc_macro_attribute]
pub fn test(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = item.into_iter().collect();
    let body = match tokens.pop() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
        _ => panic!("#[test_guard::test] must be placed on a function with a body"),
    };

    let mut closure: TokenStream = "||".parse().expect("`||` is valid Rust");
    closure.extend([TokenTree::Group(body)]);
    let mut call: TokenStream = "::test_guard::bounded"
        .parse()
        .expect("the path is valid Rust");
    call.extend([TokenTree::Group(Group::new(
        Delimiter::Parenthesis,
        closure,
    ))]);
    tokens.push(TokenTree::Group(Group::new(Delimiter::Brace, call)));

    let mut output: TokenStream = "#[test]".parse().expect("`#[test]` is valid Rust");
    output.extend(tokens);
    output
}
