use quote::{format_ident, quote};
use std::collections::HashSet;
use syn::{
    DeriveInput, Ident, LitStr, ext::IdentExt, punctuated::Punctuated, token::Comma,
};

/// Derive `Column` for a generated `<Name>Field` enum and `Table` for a struct.
///
/// ```text
/// #[derive(Table)]
/// #[table(name = "users")]
/// struct User {
///     id: i64,
///     password_hash: String,
/// }
/// ```
///
/// The field names map 1:1 to column names. Raw identifiers are supported:
/// `r#type` maps to the column `type`. The struct must have named fields and
/// must not be generic.
pub(crate) fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "`Table` cannot be derived for generic types",
        ));
    }

    let table_name = table_name(&input)?;
    let fields = named_fields(&input)?;
    let enum_name = format_ident!("{}Field", name);

    let mut variants = Vec::new();
    let mut arms = Vec::new();
    let mut seen = HashSet::new();

    for field in fields {
        let ident = field
            .ident
            .as_ref()
            .expect("named fields always have an identifier");
        let column = ident.unraw().to_string();
        let variant_name = pascal(&column);
        let variant = syn::parse_str::<Ident>(&variant_name).map_err(|_| {
            syn::Error::new_spanned(
                ident,
                format!("field `{column}` does not produce a valid variant name"),
            )
        })?;

        if !seen.insert(variant_name) {
            return Err(syn::Error::new_spanned(
                ident,
                format!("field `{column}` maps to a variant that is already in use"),
            ));
        }

        arms.push(quote! { #enum_name::#variant => #column });
        variants.push(variant);
    }

    Ok(quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum #enum_name { #(#variants),* }

        impl crate::shared::repository::Column for #enum_name {
            fn name(&self) -> &'static str {
                match self { #(#arms),* }
            }
        }

        impl crate::shared::repository::Table for #name {
            const NAME: &'static str = #table_name;
            type Col = #enum_name;
        }
    })
}

/// Read `#[table(name = "users")]`, rejecting missing and duplicate attributes.
fn table_name(input: &DeriveInput) -> syn::Result<String> {
    let mut table_name: Option<String> = None;

    for attr in &input.attrs {
        if !attr.path().is_ident("table") {
            continue;
        }

        if table_name.is_some() {
            return Err(syn::Error::new_spanned(
                attr,
                "duplicate `#[table(...)]` attribute",
            ));
        }

        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                let value: LitStr = meta.value()?.parse()?;
                table_name = Some(value.value());
                Ok(())
            } else {
                Err(meta.error("unknown key, expected `name = \"table_name\"`"))
            }
        })?;
    }

    table_name.ok_or_else(|| {
        syn::Error::new_spanned(
            &input.ident,
            "missing `#[table(name = \"table_name\")]` attribute",
        )
    })
}

fn named_fields(input: &DeriveInput) -> syn::Result<&Punctuated<syn::Field, Comma>> {
    let data = match &input.data {
        syn::Data::Struct(data) => data,
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "`Table` can only be derived for structs",
            ));
        }
    };

    match &data.fields {
        syn::Fields::Named(fields) => Ok(&fields.named),
        _ => Err(syn::Error::new_spanned(
            &input.ident,
            "`Table` requires a struct with named fields",
        )),
    }
}

/// Convert `password_hash` into `PasswordHash`.
fn pascal(value: &str) -> String {
    value
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::pascal;

    #[test]
    fn pascal_converts_snake_case() {
        assert_eq!(pascal("id"), "Id");
        assert_eq!(pascal("password_hash"), "PasswordHash");
        assert_eq!(pascal("created_at"), "CreatedAt");
        assert_eq!(pascal("foo__bar"), "FooBar");
        assert_eq!(pascal(""), "");
    }
}


