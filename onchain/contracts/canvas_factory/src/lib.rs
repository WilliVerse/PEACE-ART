//! # CanvasFactory Contract
//!
//! Soroban port of `canvas_factory.cairo`.
//! Allows anyone to create new PixelStellar canvas instances (games) and
//! maintains a registry of all created canvases.
//!
//! Each canvas is a separate deployed contract (a WASM binary uploaded and
//! instantiated via Soroban's `env.deploy()` API). The factory stores the
//! class hash (WASM hash) used for deployments and provides browse/favourite
//! functionality.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Bytes, Env, Map, String, Vec};

// ─────────────────────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────────────────────

/// Metadata returned when querying a canvas entry in the factory.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanvasEntry {
    /// Deployed canvas contract address
    pub contract_address: Address,
    /// Human-readable canvas name (must be unique)
    pub name: String,
    /// Address of the canvas host (creator)
    pub host: Address,
}

/// Keys for factory instance storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FactoryKey {
    Admin,
    CanvasWasmHash,
    CanvasCount,
}

/// Keys for per-canvas/per-user persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Canvas(u32),
    CanvasByName(String),
    Favorite(Address, u32),
}

// ─────────────────────────────────────────────────────────────────────────────
// Contract
// ─────────────────────────────────────────────────────────────────────────────

#[contract]
pub struct CanvasFactory;

#[contractimpl]
impl CanvasFactory {
    /// Initialise the factory with an admin address and the WASM hash for canvas contracts.
    ///
    /// # TODO — Implementation
    /// 1. Assert the factory is not already initialised.
    /// 2. Store `admin` under `FactoryKey::Admin` in instance storage.
    /// 3. Store `canvas_wasm_hash` under `FactoryKey::CanvasWasmHash`.
    /// 4. Set `FactoryKey::CanvasCount = 0`.
    pub fn initialize(env: Env, admin: Address, canvas_wasm_hash: Bytes) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Deploy a new canvas contract instance and register it in the factory.
    ///
    /// # TODO — Implementation
    /// 1. Require `caller.require_auth()`.
    /// 2. Assert `name` is not already registered (`DataKey::CanvasByName(name)` is absent).
    /// 3. Deploy a new canvas contract via Soroban's deployer:
    ///    ```rust
    ///    let deployed = env.deployer()
    ///        .with_current_contract(salt)
    ///        .deploy_v2(canvas_wasm_hash, ());
    ///    ```
    /// 4. Cross-contract call: invoke `initialize(init_params)` on the new canvas.
    /// 5. Store `DataKey::Canvas(id) = CanvasEntry { ... }` and
    ///    `DataKey::CanvasByName(name) = id`.
    /// 6. Increment `FactoryKey::CanvasCount`.
    /// 7. Emit `CanvasCreated { canvas_id, contract_address, name, host }`.
    ///
    /// # Soroban deployer
    /// Use a deterministic salt derived from the canvas name to make the
    /// contract address predictable and reproducible.
    pub fn create_canvas(
        env: Env,
        caller: Address,
        name: String,
        init_params: soroban_sdk::Val,
    ) -> Result<Address, ()> {
        // TODO: implement — see doc above
        todo!("create_canvas")
    }

    /// Return the `CanvasEntry` for a given canvas ID.
    ///
    /// # TODO — Implementation
    /// Read `DataKey::Canvas(canvas_id)` from persistent storage.
    pub fn get_canvas(env: Env, canvas_id: u32) -> Result<CanvasEntry, ()> {
        // TODO: env.storage().persistent().get(&DataKey::Canvas(canvas_id))
        todo!("get_canvas")
    }

    /// Return the canvas ID for a given name.
    ///
    /// # TODO — Implementation
    /// Read `DataKey::CanvasByName(name)` from persistent storage.
    pub fn get_canvas_id_by_name(env: Env, name: String) -> Result<u32, ()> {
        // TODO: env.storage().persistent().get(&DataKey::CanvasByName(name))
        todo!("get_canvas_id_by_name")
    }

    /// Mark a canvas as a favourite for the calling user.
    ///
    /// # TODO — Implementation
    /// 1. Require `caller.require_auth()`.
    /// 2. Write `DataKey::Favorite(caller, canvas_id) = true`.
    /// 3. Emit `CanvasFavorited { user: caller, canvas_id }`.
    pub fn favorite_canvas(env: Env, caller: Address, canvas_id: u32) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("favorite_canvas")
    }

    /// Remove a canvas from the calling user's favourites.
    ///
    /// # TODO — Implementation
    /// 1. Require `caller.require_auth()`.
    /// 2. Remove `DataKey::Favorite(caller, canvas_id)` or set to `false`.
    /// 3. Emit `CanvasUnfavorited { user: caller, canvas_id }`.
    pub fn unfavorite_canvas(env: Env, caller: Address, canvas_id: u32) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("unfavorite_canvas")
    }

    /// Return whether a given canvas is in a user's favourites.
    ///
    /// # TODO — Implementation
    /// Read `DataKey::Favorite(user, canvas_id)` — return `false` if absent.
    pub fn is_canvas_favorited(env: Env, user: Address, canvas_id: u32) -> bool {
        // TODO: env.storage().persistent().get(&DataKey::Favorite(user, canvas_id)).unwrap_or(false)
        todo!("is_canvas_favorited")
    }

    /// Update the WASM hash used for new canvas deployments (admin only).
    ///
    /// # TODO — Implementation
    /// 1. Require admin authorisation.
    /// 2. Write new hash to `FactoryKey::CanvasWasmHash`.
    /// 3. Emit `CanvasWasmHashUpdated { new_hash }`.
    pub fn set_canvas_wasm_hash(
        env: Env,
        admin: Address,
        new_wasm_hash: Bytes,
    ) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("set_canvas_wasm_hash")
    }

    /// Return the total number of canvases created by this factory.
    ///
    /// # TODO — Implementation
    /// Read `FactoryKey::CanvasCount` from instance storage.
    pub fn get_canvas_count(env: Env) -> u32 {
        // TODO: env.storage().instance().get(&FactoryKey::CanvasCount).unwrap_or(0)
        todo!("get_canvas_count")
    }
}
