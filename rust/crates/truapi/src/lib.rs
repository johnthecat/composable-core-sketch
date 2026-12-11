//! The product protocol, the core's extension points, and, behind the
//! `runtime` feature, the core.
//!
//! [`api`] declares one trait per service, each method tagged with its wire id.
//! The request, response and error types a trait carries sit next to it.
//! `#[wire_trait]` writes each trait's method table ([`dispatch`]), which the
//! core serves.
//!
//! The extension points are everything a host supplies to the core, one module
//! each. Every host passes [`ProductStorage`](storage::ProductStorage) and
//! [`UserConfirmation`](confirmation::UserConfirmation), and for each product
//! it frames a [`ProductContext`](product::ProductContext) and a
//! [`FrameSink`](product::FrameSink). [`Wallet`](wallet::Wallet) and
//! [`Notifier`](notifier::Notifier) are optional. They name protocol types
//! where they carry protocol data, and build without `runtime`, so a provider
//! depends on this crate without linking the core.
//!
//! The UniFFI exports sit behind the `uniffi` feature, which `runtime`
//! enables. A crate that uses this one only for its Rust types, such as the
//! product SDK, leaves it off.

use core::{
	pin::Pin,
	task::{Context, Poll},
};

use futures::Stream;
use parity_scale_codec::{Decode, Encode};

#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

// Links uniffi-bindgen-react-native's WASM runtime into this crate's npm
// package.
#[cfg(all(feature = "runtime", target_arch = "wasm32"))]
extern crate uniffi_runtime_wasm as _;

pub mod api;
mod bytes;
pub mod confirmation;
pub mod dispatch;
pub mod frame;
pub mod notifier;
pub mod product;
#[cfg(feature = "runtime")]
mod runtime;
pub mod storage;
pub mod wallet;

pub use bytes::{Bytes32, Bytes64};
#[cfg(feature = "runtime")]
pub use runtime::{HostRuntime, ProductRuntime, ProductRuntimeError};
pub use truapi_macros::{wire, wire_trait};

/// How a call failed: with the method's own error, or for a reason any method
/// can fail with.
#[derive(Debug, PartialEq, Eq, Encode, Decode)]
pub enum CallError<D> {
	/// The method's own error.
	Domain(D),
	/// The user or the host refused the call.
	Denied,
	/// The host has nothing that serves the call, such as an extension point
	/// it attached no provider for.
	Unsupported,
	/// The request did not decode.
	MalformedFrame {
		/// Why it did not decode.
		reason: String,
	},
	/// The host failed while serving the call.
	HostFailure {
		/// Human-readable reason.
		reason: String,
	},
}

/// What a subscription method returns: a stream of items that ends with its
/// interrupt value, `Err`, or by running dry.
pub struct Subscription<Item, Interrupt> {
	inner: Pin<Box<dyn Stream<Item = Result<Item, Interrupt>> + Send>>,
}

impl<Item, Interrupt> Stream for Subscription<Item, Interrupt> {
	type Item = Result<Item, Interrupt>;

	fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
		self.inner.as_mut().poll_next(cx)
	}
}

impl<Item, Interrupt> Subscription<Item, Interrupt> {
	/// Wraps a stream of items.
	pub fn new<S>(stream: S) -> Self
	where
		S: Stream<Item = Result<Item, Interrupt>> + Send + 'static,
	{
		Self { inner: Box::pin(stream) }
	}

	/// A subscription that ends at once with `interrupt`.
	pub fn interrupted(interrupt: Interrupt) -> Self
	where
		Item: Send + 'static,
		Interrupt: Send + 'static,
	{
		Self::new(futures::stream::once(core::future::ready(Err(interrupt))))
	}
}
