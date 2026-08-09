extern crate proc_macro;

use proc_macro::TokenStream; //This is a core rust type sort of like a vec but for code tokens.
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Brace};
use syn::{braced, Token, Type, Visibility, Ident, LitStr, Result};

struct GoField {
    vis: Visibility,
    ident: Ident,
    _colon: Token![:],
    ty: Type,
    tag: Option<LitStr>
}

struct GoStruct {
    vis: Visibility,
    _struct_token: Token![struct],
    ident: Ident,
    _brace_token: Brace,
    fields: Punctuated<GoField, Token![,]>
}

impl Parse for GoField {
    fn parse(input: ParseStream) -> Result<Self> {
        let vis: Visibility = input.parse()?;
        let ident: Ident = input.parse()?;
        let colon: Token![:] = input.parse()?;
        let ty: Type = input.parse()?;

        let tag = if input.peek(LitStr) {
            Some(input.parse::<LitStr>()?)
        } else {
            None
        };

        Ok(GoField { vis, ident, _colon: colon, ty, tag })
    }
}

impl Parse for GoStruct {
    fn parse(input: ParseStream) -> Result<Self> {
        let vis: Visibility = input.parse()?;
        let struct_token = input.parse()?;
        let ident: Ident = input.parse()?;
        let content;
        let braced = braced!(content in input);

        let fields = content.parse_terminated(GoField::parse, Token![,])?;

        Ok(GoStruct { vis, _struct_token: struct_token, ident, _brace_token: braced, fields: fields })
    }
}

#[proc_macro]
pub fn go_struct(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as GoStruct);
    let struct_vis = input.vis;
    let struct_name = input.ident;

    let mut generated_fields = Vec::new();

    for field in input.fields {
        let field_vis = field.vis;
        let field_name = field.ident;
        let field_type = field.ty;

        let mut serde_attrs = Vec::new();

        if let Some(tag_literal) = field.tag {
            let raw_tag = tag_literal.value();

            if let Some(stripped) = raw_tag.strip_prefix("json:") {
                let stripped = stripped.trim_matches('"');
                match stripped {
                    // if "json:-" push the skip attribute to skip serialization
                    "-" => {
                        serde_attrs.push(quote! { #[serde(skip)] });
                    }

                    _any_other_tag => {
                        let parts: Vec<&str> = stripped.split(",").collect();

                        if !parts.is_empty() {
                            let name_target = parts.first()
                                .copied()
                                .filter(|s| !s.is_empty()).
                                map(|s| s.to_string()).
                                unwrap_or_else(|| field_name.to_string());
                            serde_attrs.push(quote! {#[serde(rename = #name_target)]});
                        }
                        
                        if parts.contains(&"omitempty") {
                            serde_attrs.push(quote! {#[serde(skip_serializing_if = "Option::is_none")] });
                        }
                    }
                }
                
            }
        }

        generated_fields.push(quote! {
            #(#serde_attrs)*
            #field_vis #field_name: #field_type
        });

    }

    let expanded = quote! {
        #[derive(serde::Serialize, serde::Deserialize, Debug)]
        #struct_vis struct #struct_name {
            #(#generated_fields,)*
        }
    };

    return TokenStream::from(expanded);
}