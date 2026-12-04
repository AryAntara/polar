//! Derive macros for the application's repository layer.
//!
//! Generated code refers to `crate::shared::repository`, so these macros are
//! intended for use inside the application crate.

mod table;

use proc_macro::TokenStream;
use syn::DeriveInput;

#[proc_macro_derive(Table, attributes(table))]
pub fn derive_table(input: TokenStream) -> TokenStream {
    match table::expand(syn::parse_macro_input!(input as DeriveInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
