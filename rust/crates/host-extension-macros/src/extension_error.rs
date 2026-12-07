//! `#[extension_error]`: an extension point's error, with the catch-all variant
//! every error has and the conversions into it.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemEnum, parse_quote};

/// Expands `#[extension_error]` on an enum; it takes no arguments.
pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
	crate::no_arguments(&args, "extension_error")?;
	let mut item = syn::parse2::<ItemEnum>(item)?;
	if item.variants.iter().any(|variant| variant.ident == "Unknown") {
		return Err(syn::Error::new_spanned(
			&item.ident,
			"#[extension_error] adds `Unknown { reason }` itself; declare only the other failures",
		));
	}
	item.variants.push(parse_quote! {
		/// A failure the trait does not declare.
		#[error("{reason}")]
		Unknown {
			/// Human-readable reason.
			reason: String,
		}
	});
	let name = &item.ident;
	Ok(quote! {
		#[derive(Debug, ::thiserror::Error, ::uniffi::Error)]
		#item

		/// What a failure the trait does not declare becomes.
		impl ::core::convert::From<String> for #name {
			fn from(reason: String) -> Self {
				Self::Unknown { reason }
			}
		}

		/// What an undeclared exception thrown by a foreign implementation
		/// becomes: one in Swift, Kotlin or TypeScript that throws something
		/// other than this error.
		impl ::core::convert::From<::uniffi::UnexpectedUniFFICallbackError> for #name {
			fn from(error: ::uniffi::UnexpectedUniFFICallbackError) -> Self {
				error.reason.into()
			}
		}
	})
}
