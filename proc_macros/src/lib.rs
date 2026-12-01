use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::{parse_macro_input, punctuated::Punctuated, Error, ItemImpl, LitInt, Token};

type Args = Punctuated<LitInt, Token![,]>;

#[proc_macro_attribute]
pub fn solution(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args with Args::parse_terminated);
    let item = parse_macro_input!(item as ItemImpl);

    expand(quote!(Solution), &args, &item)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[proc_macro_attribute]
pub fn animation(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args with Args::parse_terminated);
    let item = parse_macro_input!(item as ItemImpl);

    expand(quote!(Animation), &args, &item)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(kind: TokenStream2, args: &Args, item: &ItemImpl) -> syn::Result<TokenStream2> {
    let (year, day) = match args.iter().collect::<Vec<_>>()[..] {
        [year, day] => (year, day),
        _ => return Err(Error::new(Span::call_site(), "expected (year, day)")),
    };

    let year_value: i32 = year.base10_parse()?;
    if year_value < 2015 {
        return Err(Error::new(year.span(), "year must be 2015 or later"));
    }
    let day_value: u32 = day.base10_parse()?;
    if !(1..=25).contains(&day_value) {
        return Err(Error::new(day.span(), "day must be between 1 and 25"));
    }

    let ty = &item.self_ty;
    Ok(quote! {
        #item

        ::utils::harness::inventory::submit! {
            ::utils::harness::Registration {
                kind: ::utils::harness::Kind::#kind,
                year: #year_value,
                day: #day_value,
                solve: <#ty as ::utils::harness::Solve>::solve,
            }
        }
    })
}
