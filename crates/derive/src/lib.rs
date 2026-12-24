//! `#[derive(Walk)]`: `mtg_engine_core::walk::Walk` for a type of the card
//! vocabulary, visiting every field of every variant. A type inside that
//! isn't `Walk` doesn't compile, so nothing a card can say is left out.
//!
//! - `#[walk(node = name)]` on a type: the visitor's method `name` sees each
//!   value first, and decides whether its parts are walked.
//! - `#[walk(skip)]` on a type or a field: nothing in it is walked. Say why
//!   beside it.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, Data, DeriveInput, Fields, Ident, Result};

#[proc_macro_derive(Walk, attributes(walk))]
pub fn walk(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[derive(Default)]
struct Options {
    skip: bool,
    node: Option<Ident>,
}

fn options(attrs: &[Attribute]) -> Result<Options> {
    let mut out = Options::default();
    for attr in attrs.iter().filter(|a| a.path().is_ident("walk")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                out.skip = true;
            } else if meta.path.is_ident("node") {
                out.node = Some(meta.value()?.parse()?);
            } else {
                return Err(meta.error("expected `skip` or `node = name`"));
            }
            Ok(())
        })?;
    }
    Ok(out)
}

fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
    let own = options(&input.attrs)?;
    let parts = match &input.data {
        _ if own.skip => quote!(),
        Data::Struct(data) => {
            let (pattern, walks) = fields(&data.fields)?;
            quote! { let Self #pattern = self; #walks }
        }
        Data::Enum(data) => {
            let mut arms = vec![];
            for variant in &data.variants {
                let ident = &variant.ident;
                let (pattern, walks) = fields(&variant.fields)?;
                arms.push(quote! { Self::#ident #pattern => { #walks } });
            }
            quote! { match self { #(#arms)* } }
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(name, "a union can't be walked"));
        }
    };
    let see = own.node.map(|node| {
        quote! { if !visitor.#node(self) { return; } }
    });
    Ok(quote! {
        impl crate::walk::Walk for #name {
            fn walk(&mut self, visitor: &mut dyn crate::walk::Visitor) {
                let _ = &visitor;
                #see
                #parts
            }
        }
    })
}

/// The pattern binding a variant's walked fields, and the walks of each.
fn fields(fields: &Fields) -> Result<(TokenStream, TokenStream)> {
    let mut walks = vec![];
    let mut patterns = vec![];
    for (i, field) in fields.iter().enumerate() {
        let bound = format_ident!("field_{i}");
        let skip = options(&field.attrs)?.skip;
        patterns.push(match (&field.ident, skip) {
            (Some(ident), true) => quote!(#ident: _),
            (Some(ident), false) => quote!(#ident: #bound),
            (None, true) => quote!(_),
            (None, false) => quote!(#bound),
        });
        if !skip {
            walks.push(quote! { crate::walk::Walk::walk(#bound, visitor); });
        }
    }
    let pattern = match fields {
        Fields::Named(_) => quote!({ #(#patterns),* }),
        Fields::Unnamed(_) => quote!((#(#patterns),*)),
        Fields::Unit => quote!(),
    };
    Ok((pattern, quote!(#(#walks)*)))
}
