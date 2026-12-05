use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemStruct, parse_macro_input};

/// Attribute macro that turns a struct into an adecs static component.
///
/// Adds the necessary `#[derive(...)]` for zerocopy traits (`FromBytes`,
/// `IntoBytes`, `Immutable`, `KnownLayout`), `Clone`, `Copy`, `#[repr(C)]`,
/// and an `impl StaticComponent` block.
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
///          zerocopy::KnownLayout, Clone, Copy)]
/// #[derive(Debug)]
/// #[repr(C)]
/// pub struct Position(pub f32, pub f32, pub f32);
/// impl adecs::static_components::StaticComponent for Position {}
/// ```
#[proc_macro_attribute]
pub fn static_component(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let expanded = expand_static_component(input);
    TokenStream::from(expanded)
}

fn expand_static_component(input: ItemStruct) -> proc_macro2::TokenStream {
    let attrs = &input.attrs;
    let vis = &input.vis;
    let struct_token = input.struct_token;
    let ident = &input.ident;
    let generics = &input.generics;
    let fields = &input.fields;
    let semi_token = input.semi_token;

    // Build the where clause for the impl: add the required super-trait bounds.
    // For non-generic structs this is empty; for generic structs we constrain
    // each type param with the bounds StaticComponent requires.
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let static_component_bounds: Vec<_> = generics
        .type_params()
        .map(|tp| {
            let ident = &tp.ident;
            quote! {
                #ident: ::adecs::static_components::StaticComponent
            }
        })
        .collect();

    // Build the combined where clause that includes both the user's original
    // constraints and the StaticComponent super-trait bounds.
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

    // If the struct has no `#[repr(C)]` already, add it upfront.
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
            Copy
        )]
        #(#attrs)*
        #maybe_repr_c
        #vis #struct_token #ident #generics #fields #semi_token

        impl #impl_generics ::adecs::static_components::StaticComponent
            for #ident #ty_generics
            #combined_where_clause
        {}
    }
}
