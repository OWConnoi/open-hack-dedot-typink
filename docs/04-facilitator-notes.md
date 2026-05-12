# 04. Facilitator Notes

This workshop works best as a guided build where learners complete the same
contract-to-frontend path in small checkpoints.

## Suggested Agenda

| Time | Activity |
| --- | --- |
| 10 minutes | Explain ink!, pallet-contracts, Dedot, and Typink. |
| 15 minutes | Read the chat contract and run unit tests. |
| 15 minutes | Build and deploy the contract to a testnet. |
| 15 minutes | Scaffold the Typink app and generate typed bindings. |
| 20 minutes | Implement the chat board with query, transaction, and event hooks. |
| 10 minutes | Debug, share transactions, and discuss extensions. |

## Teaching Goals

By the end, participants should understand:

- why contract metadata is the bridge between ink! and typed frontend code.
- how Typink wraps Dedot contract interactions in React hooks.
- the difference between read-only queries and signed transactions.
- how contract events can keep the UI fresh after a transaction lands.
- why validation belongs in both the contract and the UI.

## Common Issues

### The Wallet Has No Funds

Ask the learner to verify they are connected to the same testnet where the
contract was deployed, then use the matching faucet.

### The Contract Address Is Invalid

Check that the address belongs to the same network id configured in the Typink
deployment list. A valid address on one network can be useless on another.

### Type Generation Fails

Confirm that the metadata file exists and that the command points at the
`.contract` bundle produced by `cargo contract build`.

### Queries Work But Transactions Fail

Have the learner check:

- wallet connection.
- account balance.
- selected network.
- contract deployment address.
- browser console for dispatch errors.

### Events Do Not Appear

Ask the learner to refresh the latest message query after transaction success.
Event subscriptions are useful, but a query refresh is still the simplest
fallback for a workshop.

## Extension Ideas

- Add usernames with a second mapping from account to display name.
- Add moderation by letting the owner hide message ids.
- Add pagination with `get_message(id)` instead of loading the latest 20.
- Add optimistic UI for pending messages.
- Add a light-client mode after the basic RPC version works.

## Submission Checklist

- Contract unit tests pass.
- Contract metadata was generated.
- Dapp starts locally.
- A wallet can submit `sendMessage`.
- The UI refreshes after `MessageSent`.
- The facilitator has a funded demo account ready before the workshop.
