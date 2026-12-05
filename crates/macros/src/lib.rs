use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, ItemStruct, parse_macro_input};

/// Derive macro that implements `adecs::static_component::StaticComponent` for a struct.
///
/// The struct must already satisfy the super-trait bounds
/// (`FromBytes + IntoBytes + KnownLayout + Immutable`).
///
/// # Usage
///
/// ```ignore
/// use adecs::StaticComponent;
///
/// #[derive(StaticComponent)]
/// pub struct Position(pub f32, pub f32, pub f32);
/// ```
#[proc_macro_derive(StaticComponent)]
pub fn derive_static_component(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let expanded = expand_derive(input);
    TokenStream::from(expanded)
}

fn expand_derive(input: DeriveInput) -> proc_macro2::TokenStream {
    let name = &input.ident;
    let generics = &input.generics;

    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    // For generic types, add StaticComponent bounds on each type parameter.
    let static_component_bounds: Vec<_> = generics
        .type_params()
        .map(|tp| {
            let ident = &tp.ident;
            quote! {
                #ident: ::adecs::static_components::StaticComponent
            }
        })
        .collect();

    let combined_where_clause = if static_component_bounds.is_empty() {
        where_clause.map(|wc| quote! { #wc })
    } else if let Some(existing) = where_clause {
        let bounds = &static_component_bounds;
        Some(quote! {
            #existing, #(#bounds),*
        })
    } else {
        let bounds = &static_component_bounds;
        Some(quote! {
            where #(#bounds),*
        })
    };

    quote! {
        impl #impl_generics ::adecs::static_components::StaticComponent
            for #name #ty_generics
            #combined_where_clause
        {}
    }
}

/// Attribute macro that turns a struct into an adecs static component.
///
/// Adds the necessary `#[derive(...)]` for zerocopy traits (`FromBytes`,
/// `IntoBytes`, `Immutable`, `KnownLayout`), `Clone`, `Copy`, `#[repr(C)]`,
/// and `#[derive(StaticComponent)]` to implement the trait.
///
/// # Usage
///
/// ```ignore
/// use adecs::static_component;
///
/// #[static_component]
/// #[derive(Debug)]
/// pub struct Position(pub f32, pub f32, pub f32);
/// ```
///
/// Expands to roughly:
///
/// ```ignore
/// #[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::Immutable,
///          zerocopy::KnownLayout, Clone, Copy, adecs::StaticComponent)]
/// #[derive(Debug)]
/// #[repr(C)]
/// pub struct Position(pub f32, pub f32, pub f32);
/// ```
#[proc_macro_attribute]
pub fn static_component(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let expanded = expand_static_component_attr(input);
    TokenStream::from(expanded)
}

fn expand_static_component_attr(input: ItemStruct) -> proc_macro2::TokenStream {
    let attrs = &input.attrs;
    let vis = &input.vis;
    let struct_token = input.struct_token;
    let ident = &input.ident;
    let generics = &input.generics;
    let fields = &input.fields;
    let semi_token = input.semi_token;

    // If the struct has no `#[repr(C)]` already, add it.
    let has_repr_c = attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "repr")
    });

    let maybe_repr_c = if has_repr_c {
        quote! {}
    } else {
        quote! { #[repr(C)] }
    };

    quote! {
        #[derive(
            ::zerocopy::FromBytes,
            ::zerocopy::IntoBytes,
            ::zerocopy::Immutable,
            ::zerocopy::KnownLayout,
            Clone,
            Copy,
            ::adecs::StaticComponent
        )]
        #(#attrs)*
        #maybe_repr_c
        #vis #struct_token #ident #generics #fields #semi_token
    }
}
