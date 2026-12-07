//! The protocol's attributes: [`macro@wire_trait`] gives a service its wire id
//! and writes its method table, and [`macro@wire`] gives each method its own.
//!
//! A proc macro needs a crate of its own, so these live here, beside the
//! protocol crate that re-exports them; truapi's live in `truapi-macros` for
//! the same reason. The generated code names `crate::dispatch` and
//! `crate::CallError`, so the attributes are for use inside the protocol crate.
//! It also names `::parity_scale_codec` and `::futures`.

mod method_table;
mod wire;

use proc_macro::TokenStream;

/// Mark a protocol trait method with its wire id within the trait.
///
/// ```ignore
/// #[wire(id = 0)]
/// async fn sign_raw(...) -> ...;
/// ```
///
/// One id addresses every frame of the method; which leg a frame carries is
/// its `message_type` byte. The method is unchanged: [`macro@wire_trait`]
/// reads the id into the method table.
#[proc_macro_attribute]
pub fn wire(args: TokenStream, item: TokenStream) -> TokenStream {
	output(wire::expand(args.into(), item.into()))
}

/// Mark a protocol trait with its wire id, the first byte of the
/// `(trait, method)` pair every frame of its methods carries.
///
/// ```ignore
/// #[wire_trait(id = 13)]
/// pub trait Signing: Send + Sync { ... }
/// ```
///
/// Next to the trait it writes a `<TRAIT>_<METHOD>` wire pair constant per
/// method and a `methods` function: the method table the core serves. The
/// table decodes each request and calls the trait, then encodes the result.
/// Each method must carry `#[wire(id = N)]`, and take `&self` and at most one
/// request. It must return `Result<_, CallError<_>>` or
/// `Subscription<_, CallError<_>>`. A method without a request takes an empty
/// payload.
#[proc_macro_attribute]
pub fn wire_trait(args: TokenStream, item: TokenStream) -> TokenStream {
	output(wire::expand_trait(args.into(), item.into()))
}

/// A macro's expansion, or its error as a compile error.
fn output(expansion: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
	expansion.unwrap_or_else(syn::Error::into_compile_error).into()
}
