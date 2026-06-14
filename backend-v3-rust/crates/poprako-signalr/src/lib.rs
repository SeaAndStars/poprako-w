//! SignalR JSON Hub 协议子集。

pub mod protocol;
pub use protocol::{
    decode_messages, encode_message, CompletionMessage, HubMessage, InvocationMessage, PingMessage,
    SignalRError, RECORD_SEPARATOR,
};
