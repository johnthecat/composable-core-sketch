//! The core's extension points: everything a host supplies to the core is
//! declared here, one module each.
//!
//! Every host passes [`ProductStorage`](storage::ProductStorage) and
//! [`UserConfirmation`](confirmation::UserConfirmation), and for each product
//! it frames a [`ProductContext`](product::ProductContext) and a
//! [`FrameSink`](product::FrameSink). [`Wallet`](wallet::Wallet) and
//! [`Notifier`](notifier::Notifier) are optional.
//!
//! The core defines them in this crate of their own, so that a provider
//! depends on this crate alone, never on the core. They carry only their own
//! types; the product protocol stays behind the core, which translates.
//!
//! # Declaring an extension point
//!
//! [`notifier`] is the whole pattern:
//!
//! ```ignore
//! #[extension_error]
//! pub enum NotifierError {
//!     #[error("refused: {reason}")]
//!     Rejected { reason: String },
//! }
//!
//! #[extension_point]
//! pub trait Notifier: Send + Sync {
//!     async fn notify(&self, text: String) -> Result<(), NotifierError>;
//! }
//! ```
//!
//! - Each call is an `async fn(&self, owned values) -> Result<T, <Trait>Error>`.
//! - The error lists only the failures the trait declares; `Unknown { reason }` is added for
//!   everything else.
//! - A record or enum it names derives `uniffi::Record` or `uniffi::Enum`.
//! - For a value the core follows, the trait has a plain read and hands changes to a listener, also
//!   an `#[extension_point]`, as [`wallet`] does.
//!
//! Every host implements the trait in its own language from bindings UniFFI
//! generates. The README states what an implementation may and may not do on
//! the core's thread, and what happens when the core drops a call.

uniffi::setup_scaffolding!();

mod bytes;
pub mod confirmation;
pub mod notifier;
pub mod product;
pub mod storage;
pub mod wallet;

pub use bytes::{Bytes32, Bytes64};
