//! Procedural macros for the `nucode` SDK. Use them through `nucode::main`.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input,
    spanned::Spanned,
    Expr, FnArg, ItemFn, Token,
};

/// Marks the async entry point of a firmware.
///
/// The function takes the board as its first argument and may take an
/// `embassy_executor::Spawner` as its second:
///
/// ```ignore
/// #[nucode::main]
/// async fn main(board: Board) { /* ... */ }
/// ```
///
/// Pass a HAL configuration with `#[nucode::main(config = my_config())]`; the expression is
/// evaluated before the board is taken (`Board::take_with`).
///
/// The crate using this macro must depend on `embassy-executor`.
#[proc_macro_attribute]
pub fn main(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as Args);
    let f = parse_macro_input!(item as ItemFn);
    expand(args, f)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

struct Args {
    config: Option<Expr>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.is_empty() {
            return Ok(Args { config: None });
        }
        let key: syn::Ident = input.parse()?;
        if key != "config" || !input.peek(Token![=]) {
            return Err(syn::Error::new(
                key.span(),
                "expected `config = <expression>`",
            ));
        }
        input.parse::<Token![=]>()?;
        let config = input.parse()?;
        if !input.is_empty() {
            return Err(input.error("unexpected tokens after the config expression"));
        }
        Ok(Args {
            config: Some(config),
        })
    }
}

fn expand(args: Args, f: ItemFn) -> syn::Result<TokenStream2> {
    if f.sig.asyncness.is_none() {
        return Err(syn::Error::new(
            f.sig.fn_token.span(),
            "the nucode entry point must be `async fn`",
        ));
    }
    if !f.sig.generics.params.is_empty() {
        return Err(syn::Error::new(
            f.sig.generics.span(),
            "the nucode entry point cannot be generic",
        ));
    }
    if !matches!(f.sig.output, syn::ReturnType::Default) {
        return Err(syn::Error::new(
            f.sig.output.span(),
            "the nucode entry point must not return a value",
        ));
    }
    let n = f.sig.inputs.len();
    if !(1..=2).contains(&n) {
        return Err(syn::Error::new(
            f.sig.inputs.span(),
            "expected `async fn main(board: Board)` or `async fn main(board: Board, spawner: Spawner)`",
        ));
    }
    if f.sig.inputs.iter().any(|a| matches!(a, FnArg::Receiver(_))) {
        return Err(syn::Error::new(
            f.sig.inputs.span(),
            "the nucode entry point cannot take `self`",
        ));
    }

    let user = syn::Ident::new("__nucode_user_main", f.sig.ident.span());
    let mut inner = f.clone();
    inner.sig.ident = user.clone();
    inner.vis = syn::Visibility::Inherited;

    let call = if n == 2 {
        quote!(#user(__board, __spawner).await)
    } else {
        quote!(#user(__board).await)
    };
    let take = match args.config {
        Some(config) => quote!(::nucode::__private::take_board_with(#config)),
        None => quote!(::nucode::__private::take_board()),
    };
    Ok(quote! {
        #[::embassy_executor::main]
        async fn __nucode_entry(__spawner: ::embassy_executor::Spawner) {
            #inner
            let __board = #take;
            #call
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn run(args: TokenStream2, f: ItemFn) -> syn::Result<String> {
        let args: Args = syn::parse2(args)?;
        expand(args, f).map(|t| t.to_string())
    }

    #[test]
    fn default_entry_takes_the_board_with_default_config() {
        let out = run(
            quote!(),
            parse_quote!(
                async fn main(board: Board) {}
            ),
        )
        .unwrap();
        assert!(out.contains("take_board ()") && !out.contains("take_board_with"));
        assert!(out.contains("__nucode_user_main (__board) . await"));
    }

    #[test]
    fn config_expression_is_forwarded_to_take_with() {
        let out = run(
            quote!(config = my_config()),
            parse_quote!(
                async fn main(b: Board) {}
            ),
        )
        .unwrap();
        assert!(out.contains("take_board_with (my_config ())"));
    }

    #[test]
    fn spawner_is_passed_as_second_argument() {
        let out = run(
            quote!(),
            parse_quote!(
                async fn main(b: Board, s: Spawner) {}
            ),
        )
        .unwrap();
        assert!(out.contains("__nucode_user_main (__board , __spawner) . await"));
    }

    #[test]
    fn bad_attribute_arguments_are_rejected() {
        for bad in [
            quote!(fast),
            quote!(config),
            quote!(config = 1, 2),
            quote!(config = 1 extra),
        ] {
            assert!(syn::parse2::<Args>(bad).is_err());
        }
    }

    #[test]
    fn self_receivers_are_rejected() {
        let e = run(
            quote!(),
            parse_quote!(
                async fn main(self) {}
            ),
        )
        .err()
        .unwrap();
        assert!(e.to_string().contains("cannot take `self`"));
    }

    #[test]
    fn generic_entry_points_are_rejected() {
        let e = run(
            quote!(),
            parse_quote!(
                async fn main<T>(b: T) {}
            ),
        )
        .err()
        .unwrap();
        assert!(e.to_string().contains("cannot be generic"));
    }
}
