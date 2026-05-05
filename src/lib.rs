#[cfg(not(target_arch = "wasm32"))]
pub use tungstenite::TungsteniteWebSocket as WebSocket;
#[cfg(target_arch = "wasm32")]
pub use wasm::WasmWebSocket as WebSocket;

#[cfg(not(target_arch = "wasm32"))]
mod tungstenite;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub trait WebSocketClient {
    fn new(url: &str) -> Self
    where
        Self: Sized;
    fn send(&mut self, data: Vec<u8>);
    fn receive(&mut self) -> Option<WebSocketEvent>;
}

pub enum WebSocketEvent {
    Open,
    Text(String),
    Binary(Vec<u8>),
    Close,
    Error,
}
