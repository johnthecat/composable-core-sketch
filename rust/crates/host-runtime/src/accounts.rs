//! Fans the account lists the wallet pushes out to every product subscription
//! following them, as truapi's `NativeEventBus` does for the theme.

use std::sync::Mutex;

use futures::channel::mpsc;
use host_extension::wallet::{AccountsListener, WalletAccount};

use crate::lock;

/// The core's listener for the wallet's accounts: one sender per live
/// product subscription.
#[derive(Default)]
pub struct AccountsBus {
	subscribers: Mutex<Vec<mpsc::UnboundedSender<Vec<WalletAccount>>>>,
}

impl AccountsBus {
	/// Every list pushed from now on. Dropping the receiver ends the
	/// subscription; the next push forgets its sender.
	pub fn subscribe(&self) -> mpsc::UnboundedReceiver<Vec<WalletAccount>> {
		let (sender, receiver) = mpsc::unbounded();
		lock(&self.subscribers).push(sender);
		receiver
	}
}

impl AccountsListener for AccountsBus {
	fn accounts_changed(&self, accounts: Vec<WalletAccount>) {
		lock(&self.subscribers).retain(|sender| sender.unbounded_send(accounts.clone()).is_ok());
	}
}
