# PixelStellar — On-Chain Contracts

This directory contains the Soroban smart contracts for PixelStellar, providing trustless,
decentralized, and censorship-resistant game logic on the Stellar network.

On-chain events emitted by these contracts are indexed by the backend service and propagated
to all connected clients via WebSocket.

## Structure

```
onchain/
├── Cargo.toml                   # Workspace manifest
├── .cargo/config.toml           # wasm32 build target
└── contracts/
    ├── pixel_stellar/           # Main game contract
    ├── canvas_factory/          # Factory for canvas instances
    ├── canvas_nft/              # NFT contract for canvas sections
    ├── username_store/          # Address ↔ username registry
    └── quests/
        ├── pixel_quest/         # Place N pixels quest
        ├── rainbow_quest/       # Use N distinct colours quest
        ├── template_quest/      # Complete a template quest
        ├── nft_quest/           # Mint an NFT quest
        ├── hodl_quest/          # Hold token balance quest
        ├── faction_quest/       # Place pixels as faction member quest
        ├── vote_quest/          # Cast a colour vote quest
        ├── authority_quest/     # Host-granted quest
        └── username_quest/      # Register a username quest
```

## Build

```bash
stellar contract build
```

## Test

```bash
cargo test --features testutils
```

## Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/pixel_stellar.wasm \
  --network testnet \
  --source <your-secret-key>
```

## Implementation Status

All contract functions are stubbed with detailed `// TODO` implementation guides.
See [CONTRIBUTING.md](../CONTRIBUTING.md) to pick up a function and implement it.
