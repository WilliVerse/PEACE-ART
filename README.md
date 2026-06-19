# PixelStellar

> A collaborative, real-time pixel art canvas powered by Stellar Soroban smart contracts.

PixelStellar is an on-chain social art game where thousands of users collectively paint a shared canvas, one pixel at a time. Inspired by Reddit's r/place, it combines real-time WebSocket collaboration with the transparency and permissionlessness of blockchain — now built on Stellar's Soroban smart contract platform.

---

## Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Architecture](#architecture)
- [Smart Contracts](#smart-contracts)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Docker (Recommended)](#docker-recommended)
  - [Local Development](#local-development)
- [Configuration](#configuration)
- [Components](#components)
- [Contract Development](#contract-development)
- [Contributing](#contributing)
- [License](#license)

---

## Overview

PixelStellar runs in seasonal rounds. Each round lasts a configurable number of days, ending with a final snapshot of the canvas that is permanently recorded on the Stellar blockchain. Users earn placement rights through:

- **Time-gated free pixels** — one free pixel per cooldown period (configurable, typically 5 minutes)
- **Quest rewards** — extra pixels earned by completing daily and persistent quests
- **Faction membership** — bonus placement capacity shared among faction members
- **Community engagement** — liking NFTs rewards their creators

---

## Features

| Feature | Description |
|---|---|
| **Pixel Placement** | Place coloured pixels on a large shared canvas with a per-user cooldown |
| **Multi-World Canvas** | Multiple parallel canvases with independent configurations and colour palettes |
| **Faction System** | Join factions to share bonus pixel allocations and collaborate on artwork |
| **Daily Quests** | Time-limited tasks that award extra pixels on completion |
| **Main Quests** | Persistent quests available throughout the entire game round |
| **Color Voting** | Vote daily to add new colours to the active palette |
| **Art Templates** | Community art guides with optional on-chain token bounties for completion |
| **Canvas NFTs** | Mint rectangular sections of the canvas as on-chain NFTs with full metadata |
| **Username Registry** | On-chain username store linking addresses to display names |
| **Real-Time Updates** | WebSocket server broadcasts pixel placements to all connected clients instantly |

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         PixelStellar                            │
├──────────────┬──────────────┬───────────────┬───────────────────┤
│  Stellar     │   Go Backend │  Next.js 15   │  Flutter Mobile   │
│  Soroban     │   (HTTP +    │  Frontend     │  (iOS / Android)  │
│  Contracts   │   WebSocket) │               │                   │
├──────────────┴──────────────┴───────────────┴───────────────────┤
│              PostgreSQL          Redis (canvas cache)           │
└─────────────────────────────────────────────────────────────────┘
```

### Data Flow

1. Users submit pixel placements via the frontend (authenticated via Stellar wallet)
2. The Next.js frontend calls the Soroban contracts directly (or via the backend relay)
3. The Go backend indexes on-chain events and maintains a compressed canvas state in Redis
4. All connected clients receive real-time updates over WebSocket
5. PostgreSQL stores persistent analytics, quest state, and user stats

---

## Smart Contracts

All contracts are written in Rust using the [Soroban SDK](https://soroban.stellar.org/docs).

| Contract | Path | Description |
|---|---|---|
| `pixel_stellar` | `onchain/contracts/pixel_stellar/` | Main game contract — canvas, factions, quests, NFT, templates |
| `canvas_factory` | `onchain/contracts/canvas_factory/` | Factory for deploying new canvas instances |
| `canvas_nft` | `onchain/contracts/canvas_nft/` | NFT contract for minting canvas sections |
| `username_store` | `onchain/contracts/username_store/` | Bidirectional address ↔ username registry |
| `pixel_quest` | `onchain/contracts/quests/pixel_quest/` | Quest: place N pixels |
| `rainbow_quest` | `onchain/contracts/quests/rainbow_quest/` | Quest: use N distinct colours in one day |
| `template_quest` | `onchain/contracts/quests/template_quest/` | Quest: contribute to a template |
| `nft_quest` | `onchain/contracts/quests/nft_quest/` | Quest: mint an NFT |
| `hodl_quest` | `onchain/contracts/quests/hodl_quest/` | Quest: hold a minimum token balance |
| `faction_quest` | `onchain/contracts/quests/faction_quest/` | Quest: place pixels as a faction member |
| `vote_quest` | `onchain/contracts/quests/vote_quest/` | Quest: cast a daily colour vote |
| `authority_quest` | `onchain/contracts/quests/authority_quest/` | Quest: granted by the host for off-chain tasks |
| `username_quest` | `onchain/contracts/quests/username_quest/` | Quest: register a username |

> **Note:** All contract functions are currently stubbed as detailed `// TODO` items with full implementation documentation. See [Contract Development](#contract-development) for how to contribute implementations.

### Quest Interface

Every quest contract exposes the same three-function interface:

```rust
fn get_reward(env: Env) -> u32;
fn is_claimable(env: Env, user: Address, day_index: u32, calldata: Vec<Val>) -> bool;
fn claim(env: Env, user: Address, calldata: Vec<Val>) -> u32;
```

The main `pixel_stellar` contract invokes `claim` via a cross-contract call and credits the returned pixel count to the user's balance.

---

## Getting Started

### Prerequisites

| Tool | Version | Purpose |
|---|---|---|
| [Docker](https://docs.docker.com/desktop/) | 24+ | Container orchestration |
| [Docker Compose](https://docs.docker.com/compose/) | 2.20+ | Local stack management |
| [Rust](https://www.rust-lang.org/tools/install) | 1.81+ | Soroban contract development |
| [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli) | 21+ | Contract build, deploy, invoke |
| [Node.js](https://nodejs.org/) | 20+ | Frontend development |
| [Go](https://go.dev/) | 1.22+ | Backend development |

### Docker (Recommended)

```bash
# Clone the repository
git clone https://github.com/your-org/pixel-stellar.git
cd pixel-stellar

# Copy and configure environment variables
cp .env.example .env

# Start the full stack
docker compose up
```

To stop: `Ctrl-C`

Full reset (clears all state):

```bash
docker compose down --volumes
docker compose build
docker compose up
```

### Local Development

```bash
# Install all dependencies first (see dependencies.txt)
# Configure postgres user in configs/database.config.json

make integration-test-local
```

---

## Configuration

### Environment Variables

| Variable | Description | Default |
|---|---|---|
| `STELLAR_NETWORK` | Stellar network (`testnet` \| `mainnet`) | `testnet` |
| `STELLAR_RPC_URL` | Soroban RPC endpoint | Testnet horizon |
| `PIXEL_STELLAR_CONTRACT` | Deployed main contract address | — |
| `CANVAS_FACTORY_CONTRACT` | Deployed canvas factory address | — |
| `NEXT_PUBLIC_BACKEND_URL` | Backend API URL | `http://localhost:8080` |
| `NEXT_PUBLIC_WEBSOCKET_URL` | WebSocket server URL | `ws://localhost:8083` |
| `NEXT_PUBLIC_DEV_MODE` | Disable auth for local testing | `false` |

### Canvas Configuration

Canvas dimensions, colour palettes, and game timing are defined in `configs/canvas.config.json`. Key parameters:

- **Canvas size**: 1024 × 768 (configurable up to 1024 × 1024)
- **Default colours**: 15 base colours
- **Votable colours**: 25 colours eligible for daily community votes
- **Pixel cooldown**: 5 minutes per user

---

## Components

| Component | Path | Technology | Purpose |
|---|---|---|---|
| **Contracts** | `onchain/` | Rust / Soroban | On-chain game logic |
| **Backend** | `backend/` | Go 1.22 | HTTP API, WebSocket, event consumer |
| **Frontend** | `frontend-next/` | Next.js 15, TypeScript | Primary user interface |
| **Mobile** | `mobile/` | Flutter / Dart | iOS & Android app |
| **Indexer** | `indexer/` | Go | Stellar horizon event indexer |
| **Postgres** | `postgres/` | PostgreSQL 15 | Persistent analytics and state |
| **Redis** | *(docker-compose)* | Redis 7 | Compressed canvas state cache |
| **Infra** | `infra/` | Kubernetes / Helm | Production deployment charts |

---

## Contract Development

### Build

```bash
cd onchain
stellar contract build
```

### Test

```bash
cd onchain
cargo test --features testutils
```

### Deploy to Testnet

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/pixel_stellar.wasm \
  --network testnet \
  --source <your-keypair>
```

### Implement a TODO

Each function in `onchain/contracts/pixel_stellar/src/lib.rs` (and the other contracts) contains:

1. A `// TODO — Implementation` doc-comment with a numbered step-by-step guide
2. Soroban-specific notes for storage access, cross-contract calls, and event emission
3. A `todo!("function_name")` panic placeholder

To implement a function:

1. Remove the `todo!()` call
2. Follow the doc-comment steps
3. Add a matching test in `onchain/contracts/pixel_stellar/tests/`
4. Run `cargo test --features testutils` to verify

See [CONTRIBUTING.md](./CONTRIBUTING.md) for the full contribution guide.

---

## Contributing

Contributions are welcome. Please open an issue before submitting a large pull request.

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/my-feature`
3. Commit your changes following [Conventional Commits](https://www.conventionalcommits.org/)
4. Open a pull request against `main`

---

## License

[MIT](./LICENSE)
