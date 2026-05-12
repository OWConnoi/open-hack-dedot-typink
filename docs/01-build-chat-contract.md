# 01. Build The Chat Contract

This chapter creates the on-chain part of the workshop: a compact ink! chat
contract that stores public messages and emits an event whenever a user posts.

## Install Tooling

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-contract --force --locked
```

Confirm the contract tool is available:

```sh
cargo contract --version
```

## Read The Contract

The contract lives in `contracts/chat/lib.rs`. It exposes five messages:

- `owner()` returns the account that instantiated the contract.
- `message_count()` returns the number of stored messages.
- `send_message(content)` stores a new message after validation.
- `get_message(id)` returns one message by id.
- `latest_messages(limit)` returns the most recent messages first.

Messages are intentionally short. The contract rejects empty messages and
messages longer than 280 bytes so workshop participants can discuss storage
costs, user experience, and spam controls.

## Run Unit Tests

```sh
cd contracts/chat
cargo test
```

The tests cover the main workshop behaviors:

- new messages increment the counter.
- blank messages are rejected.
- latest messages are returned newest first.

## Build Contract Metadata

```sh
cargo contract build --release
```

The important output is:

```text
contracts/chat/target/ink/open_hack_chat.contract
```

That file contains the Wasm and metadata needed by deployment tools and by the
Dedot type generator.

## Deploy To A Testnet

Use any contracts-enabled Polkadot SDK testnet supported by your Typink app.
For a workshop, Pop Testnet is a practical default.

1. Fund a wallet with testnet tokens.
2. Open a contracts deployment tool such as Contracts UI or Pop CLI.
3. Upload `target/ink/open_hack_chat.contract`.
4. Call the `new()` constructor.
5. Save the deployed contract address for the frontend chapter.

## Checkpoint

You are ready to continue when you have:

- a successful `cargo test` run.
- a generated `.contract` bundle.
- a deployed contract address on a testnet.
