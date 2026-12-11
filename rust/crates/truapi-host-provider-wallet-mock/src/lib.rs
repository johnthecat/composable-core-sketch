//! A [`Wallet`] provider that simulates a wallet on a paired phone. The phone
//! holds its accounts in memory and answers each sign request after a delay;
//! a host acts as the user holding it.
//!
//! Keys and signatures are fakes derived with SHA-2: they identify an account
//! and bind a payload to it for the demo, and are not cryptographic keys or
//! signatures.

use core::time::Duration;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use futures_timer::Delay;
use sha2::{Digest, Sha256, Sha512};
use truapi::{
	Bytes32, Bytes64,
	api::{
		account::ProductAccount,
		signing::{HostSignRawError, HostSignRawRequest},
	},
	wallet::{AccountsListener, Wallet, WalletError},
};

uniffi::setup_scaffolding!();

// Links uniffi-bindgen-react-native's WASM runtime into this crate's npm
// package.
#[cfg(target_arch = "wasm32")]
extern crate uniffi_runtime_wasm as _;

/// How the phone answers a sign request once its delay has passed.
#[derive(Clone, Copy, uniffi::Enum)]
pub enum PhoneDecision {
	/// The user approves, and the wallet signs.
	Approve,
	/// The user declines: [`HostSignRawError::Rejected`].
	Decline,
	/// The phone never answers, so the sign call stays pending until the core
	/// drops it.
	Unreachable,
}

/// The simulated phone: hands out its wallet, and lets a host act as the user
/// holding it.
#[derive(uniffi::Object)]
pub struct MockPhone {
	state: Arc<Mutex<State>>,
}

struct State {
	accounts: Vec<ProductAccount>,
	decision: PhoneDecision,
	sign_delay: Duration,
	/// Where the list is pushed when it changes: the last listener given.
	listener: Option<Arc<dyn AccountsListener>>,
}

#[uniffi::export]
impl MockPhone {
	/// A phone with no accounts that approves each sign request after
	/// `sign_delay_ms` milliseconds.
	#[uniffi::constructor]
	pub fn new(sign_delay_ms: u32) -> Arc<Self> {
		let state = State {
			accounts: Vec::new(),
			decision: PhoneDecision::Approve,
			sign_delay: Duration::from_millis(sign_delay_ms.into()),
			listener: None,
		};
		Arc::new(Self { state: Arc::new(Mutex::new(state)) })
	}

	/// The phone's wallet, for a host to pass to the core or wrap.
	pub fn wallet(&self) -> Arc<dyn Wallet> {
		Arc::new(MockWallet { state: self.state.clone() })
	}

	/// Adds an account named `name`, and pushes the new list to the wallet's
	/// listener.
	pub fn add_account(&self, name: String) {
		let (accounts, listener) = {
			let mut state = lock(&self.state);
			let index = u32::try_from(state.accounts.len()).expect("a mock holds few accounts");
			let public_key = mock_public_key(&name, index);
			state.accounts.push(ProductAccount { public_key, name });
			(state.accounts.clone(), state.listener.clone())
		};
		// Outside the lock: the listener may be host code that calls back in.
		if let Some(listener) = listener {
			listener.accounts_changed(accounts);
		}
	}

	/// Sets how the phone answers sign requests, including those still waiting
	/// for their delay.
	pub fn set_decision(&self, decision: PhoneDecision) {
		lock(&self.state).decision = decision;
	}

	/// Sets how long the phone takes to answer sign requests made from now on.
	pub fn set_sign_delay(&self, sign_delay_ms: u32) {
		lock(&self.state).sign_delay = Duration::from_millis(sign_delay_ms.into());
	}
}

/// The wallet on the phone.
struct MockWallet {
	state: Arc<Mutex<State>>,
}

#[async_trait::async_trait]
impl Wallet for MockWallet {
	async fn accounts(&self) -> Result<Vec<ProductAccount>, WalletError> {
		Ok(lock(&self.state).accounts.clone())
	}

	async fn sign(&self, request: HostSignRawRequest) -> Result<Bytes64, HostSignRawError> {
		let sign_delay = lock(&self.state).sign_delay;
		Delay::new(sign_delay).await;
		let (decision, known) = {
			let state = lock(&self.state);
			let known =
				state.accounts.iter().any(|account| account.public_key == request.public_key);
			(state.decision, known)
		};
		match decision {
			PhoneDecision::Approve if known => Ok(mock_signature(&request)),
			PhoneDecision::Approve => Err(HostSignRawError::UnknownAccount),
			PhoneDecision::Decline => Err(HostSignRawError::Rejected),
			PhoneDecision::Unreachable => core::future::pending().await,
		}
	}

	fn set_accounts_listener(&self, listener: Arc<dyn AccountsListener>) {
		lock(&self.state).listener = Some(listener);
	}
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Fake public key: a hash of the account's name and position.
fn mock_public_key(name: &str, index: u32) -> Bytes32 {
	Sha256::new()
		.chain_update(b"sketch mock account")
		.chain_update(name)
		.chain_update(index.to_le_bytes())
		.finalize()
		.into()
}

/// Fake signature: a hash of the public key and the payload.
fn mock_signature(request: &HostSignRawRequest) -> Bytes64 {
	Sha512::new()
		.chain_update(b"sketch mock signature")
		.chain_update(request.public_key)
		.chain_update(&request.payload)
		.finalize()
		.into()
}

#[cfg(test)]
mod tests;
