//! The attributes the interface crate, `host-extension`, declares its
//! extension points with: [`macro@extension_point`] on each trait and
//! [`macro@extension_error`] on its error.
//!
//! The generated code names `::uniffi`, `::async_trait` and `::thiserror`,
//! which the crate using a macro depends on.

mod extension_error;

use proc_macro::TokenStream;
use quote::quote;

/// Declare an extension point: a trait that a provider or host code
/// implements, in Rust, Swift, Kotlin or TypeScript. A listener the core hands
/// to an extension point is declared the same way.
///
/// ```ignore
/// #[extension_point]
/// pub trait Notifier: Send + Sync {
///     async fn notify(&self, text: String) -> Result<(), NotifierError>;
/// }
/// ```
///
/// It adds the UniFFI export that reaches every host, and `async_trait`.
#[proc_macro_attribute]
pub fn extension_point(args: TokenStream, item: TokenStream) -> TokenStream {
	if let Err(error) = no_arguments(&args.into(), "extension_point") {
		return error.into_compile_error().into();
	}
	let item = proc_macro2::TokenStream::from(item);
	quote! {
		#[::uniffi::export(with_foreign)]
		#[::async_trait::async_trait]
		#item
	}
	.into()
}

/// Declare an extension point's error, named `<Trait>Error`.
///
/// Write only the failures the trait declares, each with its own
/// `#[error("…")]` message. The attribute adds:
///
/// - the `Unknown { reason }` variant, which every other failure becomes, whatever a Swift, Kotlin
///   or TypeScript implementation throws included;
/// - `From<String>` into it;
/// - `Debug`, `thiserror::Error` and `uniffi::Error`.
#[proc_macro_attribute]
pub fn extension_error(args: TokenStream, item: TokenStream) -> TokenStream {
	extension_error::expand(args.into(), item.into())
		.unwrap_or_else(syn::Error::into_compile_error)
		.into()
}

/// Fails unless the attribute `name` was given no arguments.
fn no_arguments(args: &proc_macro2::TokenStream, name: &str) -> syn::Result<()> {
	match args.is_empty() {
		true => Ok(()),
		false => Err(syn::Error::new_spanned(args, format!("#[{name}] takes no arguments"))),
	}
}
