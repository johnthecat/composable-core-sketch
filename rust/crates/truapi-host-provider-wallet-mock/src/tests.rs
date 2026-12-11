use futures::executor::block_on;

use super::*;

/// A phone answering at once, holding the accounts `names`, and its wallet.
fn phone_with(names: &[&str]) -> (Arc<MockPhone>, Arc<dyn Wallet>, Vec<ProductAccount>) {
	let phone = MockPhone::new(0);
	for name in names {
		phone.add_account(name.to_string());
	}
	let wallet = phone.wallet();
	let accounts = block_on(wallet.accounts()).unwrap();
	(phone, wallet, accounts)
}

fn sign_request(account: &ProductAccount) -> HostSignRawRequest {
	HostSignRawRequest { public_key: account.public_key, payload: b"hello".to_vec() }
}

#[test]
fn the_phone_answers_each_request_as_it_was_last_told() {
	let (phone, wallet, accounts) = phone_with(&["alice"]);
	let alice = sign_request(&accounts[0]);

	let approved = block_on(wallet.sign(alice.clone()));
	phone.set_decision(PhoneDecision::Decline);
	let declined = block_on(wallet.sign(alice.clone()));
	phone.set_decision(PhoneDecision::Unreachable);
	let mut unreachable = wallet.sign(alice);
	let unanswered = block_on(futures::future::poll_immediate(&mut unreachable)).is_none();

	assert_eq!(
		(approved.map(|_| ()), declined.map(|_| ()), unanswered),
		(Ok(()), Err(HostSignRawError::Rejected), true),
	);
}

#[test]
fn a_signature_binds_the_payload_to_the_account() {
	let (_phone, wallet, accounts) = phone_with(&["alice", "bob"]);
	let [alice, bob] = accounts.as_slice() else { panic!("two accounts") };

	let by_alice = block_on(wallet.sign(sign_request(alice))).unwrap();
	let by_bob = block_on(wallet.sign(sign_request(bob))).unwrap();
	let again_by_alice = block_on(wallet.sign(sign_request(alice))).unwrap();

	assert_ne!(by_alice, by_bob);
	assert_eq!(by_alice, again_by_alice);
}

#[test]
fn signing_with_an_account_the_wallet_does_not_hold_fails() {
	let (_phone, wallet, _) = phone_with(&[]);
	let stranger = HostSignRawRequest { public_key: [7; 32], payload: Vec::new() };

	assert_eq!(block_on(wallet.sign(stranger)), Err(HostSignRawError::UnknownAccount));
}

/// Records every list pushed to it.
#[derive(Default)]
struct RecordingListener(Mutex<Vec<Vec<String>>>);

impl AccountsListener for RecordingListener {
	fn accounts_changed(&self, accounts: Vec<ProductAccount>) {
		self.0
			.lock()
			.unwrap()
			.push(accounts.into_iter().map(|account| account.name).collect());
	}
}

#[test]
fn an_added_account_is_pushed_to_the_last_listener_given() {
	let (phone, wallet, _) = phone_with(&["alice"]);
	let replaced = Arc::new(RecordingListener::default());
	let current = Arc::new(RecordingListener::default());

	wallet.set_accounts_listener(replaced.clone());
	wallet.set_accounts_listener(current.clone());
	phone.add_account("bob".into());

	assert_eq!(
		(replaced.0.lock().unwrap().clone(), current.0.lock().unwrap().clone()),
		(vec![], vec![vec!["alice".to_string(), "bob".to_string()]]),
	);
}
