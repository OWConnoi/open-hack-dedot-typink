#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod open_hack_chat {
    use ink::prelude::string::String;
    use ink::prelude::vec::Vec;
    use ink::storage::Mapping;

    const MAX_MESSAGE_BYTES: usize = 280;

    #[derive(Clone, Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub struct Message {
        pub id: u64,
        pub author: AccountId,
        pub content: String,
        pub timestamp: Timestamp,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum ChatError {
        EmptyMessage,
        MessageTooLong,
    }

    #[ink(storage)]
    pub struct OpenHackChat {
        owner: AccountId,
        next_id: u64,
        messages: Mapping<u64, Message>,
    }

    #[ink(event)]
    pub struct MessageSent {
        #[ink(topic)]
        id: u64,
        #[ink(topic)]
        author: AccountId,
        content: String,
        timestamp: Timestamp,
    }

    impl OpenHackChat {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                owner: Self::env().caller(),
                next_id: 0,
                messages: Mapping::default(),
            }
        }

        #[ink(message)]
        pub fn owner(&self) -> AccountId {
            self.owner
        }

        #[ink(message)]
        pub fn message_count(&self) -> u64 {
            self.next_id
        }

        #[ink(message)]
        pub fn send_message(&mut self, content: String) -> Result<u64, ChatError> {
            let trimmed = content.trim();

            if trimmed.is_empty() {
                return Err(ChatError::EmptyMessage);
            }

            if trimmed.as_bytes().len() > MAX_MESSAGE_BYTES {
                return Err(ChatError::MessageTooLong);
            }

            let id = self.next_id;
            let author = self.env().caller();
            let timestamp = self.env().block_timestamp();
            let message = Message {
                id,
                author,
                content: trimmed.into(),
                timestamp,
            };

            self.messages.insert(id, &message);
            self.next_id = self.next_id.saturating_add(1);

            self.env().emit_event(MessageSent {
                id,
                author,
                content: message.content.clone(),
                timestamp,
            });

            Ok(id)
        }

        #[ink(message)]
        pub fn get_message(&self, id: u64) -> Option<Message> {
            self.messages.get(id)
        }

        #[ink(message)]
        pub fn latest_messages(&self, limit: u32) -> Vec<Message> {
            let total = self.next_id;
            let take = core::cmp::min(limit as u64, total);
            let mut result = Vec::new();

            for offset in 0..take {
                let id = total - 1 - offset;

                if let Some(message) = self.messages.get(id) {
                    result.push(message);
                }
            }

            result
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[ink::test]
        fn stores_messages() {
            let mut chat = OpenHackChat::new();

            assert_eq!(chat.message_count(), 0);
            assert_eq!(chat.send_message("hello typink".into()), Ok(0));
            assert_eq!(chat.message_count(), 1);

            let message = chat.get_message(0).expect("message should be stored");
            assert_eq!(message.id, 0);
            assert_eq!(message.content, "hello typink");
        }

        #[ink::test]
        fn rejects_empty_messages() {
            let mut chat = OpenHackChat::new();

            assert_eq!(
                chat.send_message("   ".into()),
                Err(ChatError::EmptyMessage)
            );
            assert_eq!(chat.message_count(), 0);
        }

        #[ink::test]
        fn returns_latest_messages_first() {
            let mut chat = OpenHackChat::new();

            chat.send_message("first".into()).unwrap();
            chat.send_message("second".into()).unwrap();

            let latest = chat.latest_messages(2);

            assert_eq!(latest.len(), 2);
            assert_eq!(latest[0].content, "second");
            assert_eq!(latest[1].content, "first");
        }
    }
}
