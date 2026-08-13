extern crate proc_macro;


use proc_macro::TokenStream; //This is a core rust type sort of like a vec but for code tokens.
use quote::quote;
use syn::Visibility::{Inherited};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Brace};
use syn::{braced, Token, Type, Visibility, Ident, LitStr, Result};


struct GoField {
    vis: Visibility,
    is_pvt: bool,
    ident: Ident,
    _colon: Token![:],
    ty: Type,
    tag: Option<LitStr>

}

struct GoStruct {
    attrs: Vec<syn::Attribute>,
    vis: Visibility,
    _struct_token: Token![struct],
    ident: Ident,
    _brace_token: Brace,
    fields: Punctuated<GoField, Token![,]>
}

impl Parse for GoField {
    fn parse(input: ParseStream) -> Result<Self> {
        let (vis, is_pvt): (Visibility, bool) = decide_visibility(input)?;
        let ident: Ident = input.parse()?;
        let colon: Token![:] = input.parse()?;
        let ty: Type = input.parse()?;

        let tag = if input.peek(LitStr) {
            Some(input.parse::<LitStr>()?)
        } else {
            None
        };

        Ok(GoField { vis, is_pvt ,ident, _colon: colon, ty, tag })
    }
}

fn decide_visibility(input: ParseStream) -> syn::Result<(Visibility, bool)> {
    syn::custom_keyword!(pvt);
    let mut vis: Visibility;
    if input.peek(pvt) {
        let _pvt_token: pvt = input.parse()?;
        return Ok((Inherited, true));
    } 
    vis = input.parse()?;
    vis = match vis {
        Inherited => syn::parse_quote!(pub),
        other => other
    };
    Ok((vis, false))
}

fn is_option(ty: &Type) -> bool {
    match ty {
        Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Option"),

        _ => false,
    }
}

impl Parse for GoStruct {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(syn::Attribute::parse_outer)?;
        let (vis, _is_pvt): (Visibility, bool) = decide_visibility(input)?;
        
        let struct_token = input.parse()?;
        let ident: Ident = input.parse()?;
        let content;
        let braced = braced!(content in input);

        let fields = content.parse_terminated(GoField::parse, Token![,])?;

        Ok(GoStruct { attrs ,vis, _struct_token: struct_token, ident, _brace_token: braced, fields: fields })
    }
}

struct MultiStruct {
    structs: Vec<GoStruct>
}

impl Parse for MultiStruct {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut structs = Vec::new();

        while !input.is_empty() {
            structs.push(input.parse::<GoStruct>()?);
        }

        Ok(MultiStruct { structs })
    }
}

#[proc_macro]
pub fn simple_json(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as MultiStruct);

    let mut expanded = Vec::new();

    for s in input.structs {
        match expand_struct(s) {
            Ok(tokens) => expanded.push(tokens),
            Err(error) => return proc_macro::TokenStream::from(error.into_compile_error())
        }
    }

    proc_macro::TokenStream::from(quote! {
        #(#expanded)*
    })
    
}

fn expand_struct(input: GoStruct) -> Result<proc_macro2::TokenStream> {
    let attrs = input.attrs;
    let struct_vis = input.vis;
    let struct_name = input.ident;

    let mut generated_fields = Vec::new();

    for field in input.fields {
        let field_vis = field.vis;
        let field_name = field.ident;
        let field_type = &field.ty;

        if field.is_pvt {
            generated_fields.push(quote! { 
                #field_vis #field_name: #field_type
            });
            continue;
        }
        
        let mut serde_attrs = Vec::new(); // Won't become Vec<unknown> if I conditionally populate and (go to line 156)

        if let Some(tag_literal) = field.tag {
            let raw_tag = tag_literal.value();
            if let Some(stripped) = raw_tag.strip_prefix("json:") {
                let stripped = stripped.trim_matches('"');
                match stripped {
                    "-" => {
                        serde_attrs.push(quote! { #[serde(skip)] });
                    }

                    _any_other_tag => {

                        let parts: Vec<&str> = stripped.split(",").collect();
                        if !parts.is_empty() {
                            let json_name = match parts[0] {
                                "" => field_name.to_string(),
                                any_other_name => {
                                    any_other_name.to_string()
                                }
                            };
                            serde_attrs.push(quote! {#[serde(rename = #json_name)]});
                        }
                        if parts.contains(&"omitempty") {
                            if !is_option(field_type) {
                                return Err(
                                    syn::Error::new(tag_literal.span(), 
                                    "`omitempty` requires a Option<T> field"),
                                );
                            }
                            serde_attrs.push( quote! { #[serde(skip_serializing_if = "Option::is_none")] } );
                        }
                    }
                }
            }
        }
        generated_fields.push(quote! { // if serde_attrs is an empty vector no problems will be caused?
            #(#serde_attrs)*
            #field_vis #field_name: #field_type
         });
    }

    let include_serde = quote! { #[derive(serde::Serialize, serde::Deserialize, Debug)] };
    
    Ok(quote! {
        #(#attrs)*
        #include_serde
        #struct_vis struct #struct_name {
            #(#generated_fields,)*
        }
    })

}