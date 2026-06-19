//! # UsernameStore Contract
//!
//! Soroban port of `username_store/username_store.cairo`.
//! Provides a simple bidirectional mapping between Stellar addresses and
//! human-readable display names. Each address may register at most one
//! username, and each username is globally unique.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

/// Storage key types for the username store.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Key {
    /// address → username
    AddressToUsername(Address),
    /// username → address  (for reverse lookup and uniqueness checks)
    UsernameToAddress(String),
}

#[contract]
pub struct UsernameStore;

#[contractimpl]
impl UsernameStore {
    /// Register a username for the calling address.
    ///
    /// # TODO — Implementation
    /// 1. Require `caller.require_auth()`.
    /// 2. Assert `username` is not empty and does not exceed 31 characters.
    /// 3. Assert `Key::UsernameToAddress(username.clone())` is absent in
    ///    persistent storage (username is unique).
    /// 4. If the caller already has a username, remove the old reverse mapping.
    /// 5. Write `Key::AddressToUsername(caller) = username`.
    /// 6. Write `Key::UsernameToAddress(username) = caller`.
    /// 7. Emit `UsernameRegistered { user: caller, username }`.
    pub fn register_username(env: Env, caller: Address, username: String) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("register_username")
    }

    /// Return the username for a given address, or None if not registered.
    ///
    /// # TODO — Implementation
    /// Read `Key::AddressToUsername(user)` from persistent storage.
    pub fn get_username(env: Env, user: Address) -> Option<String> {
        // TODO: env.storage().persistent().get(&Key::AddressToUsername(user))
        todo!("get_username")
    }

    /// Return the address registered to a given username, or None if not found.
    ///
    /// # TODO — Implementation
    /// Read `Key::UsernameToAddress(username)` from persistent storage.
    pub fn get_username_address(env: Env, username: String) -> Option<Address> {
        // TODO: env.storage().persistent().get(&Key::UsernameToAddress(username))
        todo!("get_username_address")
    }

    /// Unregister (clear) the caller's username.
    ///
    /// # TODO — Implementation
    /// 1. Require `caller.require_auth()`.
    /// 2. Read the current username — return early if none.
    /// 3. Remove both `AddressToUsername` and `UsernameToAddress` entries.
    /// 4. Emit `UsernameUnregistered { user: caller }`.
    pub fn unregister_username(env: Env, caller: Address) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("unregister_username")
    }
}
