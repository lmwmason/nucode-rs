//! Procedural macros for the `nucode` SDK. Use them through `nucode::main`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse::Nothing, parse_macro_input, spanned::Spanned, FnArg, ItemFn};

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
/// The crate using this macro must depend on `embassy-executor`.
#[proc_macro_attribute]
pub fn main(args: TokenStream, item: TokenStream) -> TokenStream {
    parse_macro_input!(args as Nothing);
    let f = parse_macro_input!(item as ItemFn);
    expand(f).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn expand(f: ItemFn) -> syn::Result<TokenStream2> {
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
    Ok(quote! {
        #[::embassy_executor::main]
        async fn __nucode_entry(__spawner: ::embassy_executor::Spawner) {
            #inner
            let __board = ::nucode::__private::take_board();
            #call
        }
    })
}
