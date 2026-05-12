# 02. Create The Typink Dapp

This chapter scaffolds the frontend with Typink and generates typed contract
bindings from the ink! metadata.

Typink is a React hooks toolkit for Polkadot contract dapps. It uses Dedot
under the hood and gives the UI type-safe contract queries, transactions, and
event watchers.

## Scaffold The App

From the repository root:

```sh
pnpm create typink@latest open-hack-chat
cd open-hack-chat
```

Choose the ink! template that matches the contract target chain. For the
contract in this repository, choose the ink! v5 / pallet-contracts path unless
your facilitator has migrated the exercise to ink! v6.

Start the app once to confirm the scaffold is healthy:

```sh
pnpm install
pnpm dev
```

## Add Contract Metadata

Copy the contract bundle generated in chapter 1:

```sh
mkdir -p src/contracts/artifacts
cp ../contracts/chat/target/ink/open_hack_chat.contract src/contracts/artifacts/
```

## Generate TypeScript Bindings

Use Dedot's Typink generator:

```sh
npx dedot typink \
  -m src/contracts/artifacts/open_hack_chat.contract \
  -o src/contracts/types
```

After this finishes, the frontend has a typed API for the chat contract. The
exact generated type name depends on the generator version, but it will be in
`src/contracts/types/open_hack_chat`.

## Register The Deployment

Add the deployed address from chapter 1 to your contract deployment list. The
shape is:

```ts
import chatMetadata from './artifacts/open_hack_chat.contract';
import { popTestnet } from './networks';

export enum ContractId {
  CHAT = 'chat',
}

export const deployments = [
  {
    id: ContractId.CHAT,
    metadata: chatMetadata,
    address: 'PASTE_DEPLOYED_CONTRACT_ADDRESS',
    network: popTestnet.id,
  },
];
```

If your generated Typink scaffold uses a different network registry file, keep
the same idea and adapt the import paths to the scaffold.

## Checkpoint

You are ready to continue when:

- the app starts locally.
- `src/contracts/artifacts/open_hack_chat.contract` exists.
- generated types exist under `src/contracts/types`.
- the deployment list has the contract address and network id.
