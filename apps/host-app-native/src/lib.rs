//! A native host's own crate: it links the core and the providers the host
//! uses into one library. Each crate exports its own API through UniFFI, the
//! `HostRuntime` and its constructor included, so this crate adds nothing.
//!
//! `README.md` describes its role in the demo.

use product_sdk as _;
use truapi as _;
use truapi_host_provider_notifier_log as _;
use truapi_host_provider_wallet_mock as _;
