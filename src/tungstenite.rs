use std::{
    mem,
    net::TcpStream,
    thread::{self, JoinHandle},
};

use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

use crate::{WebSocketClient, WebSocketEvent};

pub enum TungsteniteWebSocket {
    Connecting(JoinHandle<Result<WebSocket<MaybeTlsStream<TcpStream>>, tungstenite::Error>>),
    Connected(WebSocket<MaybeTlsStream<TcpStream>>),
    Disconnected,
}

impl WebSocketClient for TungsteniteWebSocket {
    fn new(url: &str) -> Self {
        let url = url.to_string();
        Self::Connecting(thread::spawn(move || {
            tungstenite::connect(url)
                .map(|(s, _)| {
                    match s.get_ref() {
                        MaybeTlsStream::Plain(s) => s.set_nonblocking(true)?,
                        _ => unimplemented!(),
                    };
                    Ok(s)
                })
                .flatten()
        }))
    }

    fn send(&mut self, data: Vec<u8>) {
        let Self::Connected(socket) = self else {
            return;
        };

        let _ = socket.write(Message::Binary(data.into()));
    }

    fn receive(&mut self) -> Option<WebSocketEvent> {
        match self {
            Self::Connecting(handle) => {
                if handle.is_finished() {
                    let Self::Connecting(handle) = mem::replace(self, Self::Disconnected) else {
                        unreachable!()
                    };

                    match handle.join() {
                        Ok(Ok(socket)) => {
                            *self = Self::Connected(socket);
                            Some(WebSocketEvent::Open)
                        }
                        Ok(Err(_)) => {
                            *self = Self::Disconnected;
                            Some(WebSocketEvent::Error)
                        }
                        Err(_) => {
                            *self = Self::Disconnected;
                            Some(WebSocketEvent::Error)
                        }
                    }
                } else {
                    None
                }
            }
            Self::Connected(socket) => {
                socket.flush().ok()?;
                match socket.read() {
                    Ok(Message::Text(data)) => Some(WebSocketEvent::Text(data.to_string())),
                    Ok(Message::Binary(data)) => Some(WebSocketEvent::Binary(data.into())),
                    Ok(_) => None,
                    Err(tungstenite::Error::Io(error))
                        if error.kind() == std::io::ErrorKind::WouldBlock =>
                    {
                        None
                    }
                    Err(
                        tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed,
                    ) => {
                        *self = Self::Disconnected;
                        Some(WebSocketEvent::Close)
                    }
                    Err(_) => {
                        *self = Self::Disconnected;
                        Some(WebSocketEvent::Error)
                    }
                }
            }
            Self::Disconnected => None,
        }
    }
}
