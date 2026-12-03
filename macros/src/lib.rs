use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, LitStr, parse_macro_input};

#[proc_macro_derive(Table, attributes(table))]
pub fn derive_table(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let enum_name = format_ident!("{}Field", name);

    // read #[table(name = "users")]
    let mut table_name: Option<String> = None;
    for attr in &input.attrs {
        if attr.path().is_ident("table") {
            let parsed = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") {
                    let s: LitStr = meta.value()?.parse()?;
                    table_name = Some(s.value());
                    Ok(())
                } else {
                    Err(meta.error("atribut does not known, name = \"...\""))
                }
            });
            if let Err(e) = parsed {
                return e.to_compile_error().into();
            }
        }
    }
    let Some(table_name) = table_name else {
        return syn::Error::new_spanned(name, "tambahkan #[table(name = \"nama_tabel\")]")
            .to_compile_error()
            .into();
    };

    // take field struct
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return syn::Error::new_spanned(name, "hanya untuk struct dengan field bernama")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(name, "hanya untuk struct")
                .to_compile_error()
                .into();
        }
    };

    let mut variants = Vec::new();
    let mut arms = Vec::new();
    for f in fields {
        let col = f.ident.as_ref().unwrap().to_string();
        let variant = format_ident!("{}", pascal(&col));
        arms.push(quote! { #enum_name::#variant => #col });
        variants.push(variant);
    }

    quote! {
        #[derive(Debug, Clone, Copy)]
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

    }
    .into()
}

fn pascal(s: &str) -> String {
    s.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}
