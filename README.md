# Open Hack Dedot Typink

Workshop material for building a decentralized chat application with an
ink! smart contract, Dedot, and Typink.

This repository is structured as a hands-on tutorial. Learners first build
and deploy the chat contract, then connect it to a type-safe React dapp using
Typink hooks powered by Dedot.

## What You Will Build

- An ink! chat contract that stores short public messages on-chain.
- A generated TypeScript API for the contract metadata.
- A Typink dapp that can read chat history, send new messages, and watch
  `MessageSent` events.
- A workshop path that facilitators can run in 60 to 90 minutes.

## Repository Layout

```text
contracts/chat/                  ink! chat contract source
docs/01-build-chat-contract.md   build and test the contract
docs/02-create-typink-dapp.md    scaffold a Typink/Dedot frontend
docs/03-wire-chat-board.md       implement the chat UI with hooks
docs/04-facilitator-notes.md     workshop flow and troubleshooting
```

## Prerequisites

- Rust stable with the `wasm32-unknown-unknown` target.
- `cargo-contract` for building ink! contracts.
- Node.js 20 or newer.
- A package manager supported by `create-typink` such as pnpm, yarn, npm, or
  bun.
- A browser wallet such as SubWallet, Talisman, or Polkadot.js extension.
- Testnet tokens on a contracts-enabled Polkadot SDK chain such as Pop
  Testnet.

## Quick Start

Build the contract:

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-contract --force --locked
cd contracts/chat
cargo contract build --release
```

Create a Typink app:

```sh
pnpm create typink@latest open-hack-chat
cd open-hack-chat
```

Copy the generated contract bundle into the dapp and generate typed hooks:

```sh
mkdir -p src/contracts/artifacts
cp ../contracts/chat/target/ink/open_hack_chat.contract src/contracts/artifacts/
npx dedot typink -m src/contracts/artifacts/open_hack_chat.contract -o src/contracts/types
```

Follow the tutorial chapters in order:

1. [Build the chat contract](docs/01-build-chat-contract.md)
2. [Create the Typink dapp](docs/02-create-typink-dapp.md)
3. [Wire the chat board](docs/03-wire-chat-board.md)
4. [Run the workshop](docs/04-facilitator-notes.md)

## References

- [Typink documentation](https://docs.dedot.dev/typink)
- [Dedot documentation](https://docs.dedot.dev)
- [ink! documentation](https://use.ink)
- [Typink demo app](https://github.com/sinzii/typink-demo)
