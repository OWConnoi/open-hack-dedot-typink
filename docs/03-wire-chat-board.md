# 03. Wire The Chat Board

This chapter connects the UI to the deployed contract with Typink hooks.

## Create A Chat Component

Create `src/components/ChatBoard.tsx` in the generated Typink app.

```tsx
import { useCallback, useMemo, useState, type FormEvent } from 'react';
import {
  txToaster,
  useContract,
  useContractQuery,
  useContractTx,
  useWatchContractEvent,
} from 'typink';
import { ContractId } from '../contracts/deployments';
import { OpenHackChatContractApi } from '../contracts/types/open_hack_chat';

type ChatMessage = {
  id: bigint | number;
  author: string;
  content: string;
  timestamp: bigint | number;
};

export function ChatBoard() {
  const [draft, setDraft] = useState('');
  const [eventMessages, setEventMessages] = useState<ChatMessage[]>([]);
  const { contract } = useContract<OpenHackChatContractApi>(ContractId.CHAT);

  const latestQuery = useContractQuery({
    contract,
    fn: 'latestMessages',
    args: [20],
    watch: true,
  });

  const sendMessage = useContractTx(contract, 'sendMessage');

  useWatchContractEvent(
    contract,
    'MessageSent',
    useCallback((events) => {
      const messages = events.map((event) => event.data as ChatMessage);
      setEventMessages((current) => [...messages, ...current].slice(0, 20));
      latestQuery.refresh();
    }, [latestQuery])
  );

  const messages = useMemo(() => {
    const chainMessages = (latestQuery.data ?? []) as ChatMessage[];
    const byId = new Map<string, ChatMessage>();

    [...eventMessages, ...chainMessages].forEach((message) => {
      byId.set(message.id.toString(), message);
    });

    return Array.from(byId.values()).sort((a, b) => {
      return Number(b.id) - Number(a.id);
    });
  }, [eventMessages, latestQuery.data]);

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();

    const content = draft.trim();
    if (!content) return;

    const toaster = txToaster('Sending message...');

    try {
      await sendMessage.signAndSend({
        args: [content],
        callback: (result) => {
          toaster.onTxProgress(result);

          if (result.status.type === 'BestChainBlockIncluded' && !result.dispatchError) {
            setDraft('');
            latestQuery.refresh();
          }
        },
      });
    } catch (error) {
      toaster.onTxError(error);
    }
  };

  return (
    <section>
      <h1>Open Hack Chat</h1>

      <form onSubmit={onSubmit}>
        <textarea
          value={draft}
          maxLength={280}
          placeholder="Write a public on-chain message"
          onChange={(event) => setDraft(event.target.value)}
        />
        <button type="submit" disabled={sendMessage.inBestBlockProgress}>
          {sendMessage.inBestBlockProgress ? 'Sending...' : 'Send'}
        </button>
      </form>

      {latestQuery.isLoading ? (
        <p>Loading messages...</p>
      ) : (
        <ol>
          {messages.map((message) => (
            <li key={message.id.toString()}>
              <strong>#{message.id.toString()}</strong>
              <p>{message.content}</p>
              <small>{message.author}</small>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
```

## Add The Board To The App

Import the component into your generated app:

```tsx
import { ChatBoard } from './components/ChatBoard';

export default function App() {
  return <ChatBoard />;
}
```

Keep the provider and wallet setup from the Typink scaffold. The chat board
should live inside that provider so `useContract`, `useContractTx`, and wallet
state are available.

## Exercise: Improve The UI

Once the base flow works, add:

- connected account and network display.
- remaining character count.
- disabled send button when no wallet is connected.
- links to block explorer extrinsics.
- a small empty state when no messages exist yet.

## Checkpoint

The dapp is complete when a participant can:

1. connect a wallet.
2. read the latest stored messages.
3. send a new message.
4. see the message appear without refreshing the page.
