use sapp_jsutils::{JsObject, JsObjectWeak};

use crate::web_socket::{WebSocketClient, WebSocketEvent};

#[unsafe(no_mangle)]
extern "C" fn web_socket_crate_version() -> u32 {
    1
}

unsafe extern "C" {
    fn web_socket_new(addr: JsObject) -> JsObject;
    fn web_socket_send(socket: JsObjectWeak, data: JsObject);
    fn web_socket_receive(socket: JsObjectWeak) -> JsObject;
    fn web_socket_close(socket: JsObjectWeak);
}

pub struct WasmWebSocket(JsObject);

impl WebSocketClient for WasmWebSocket {
    fn new(url: &str) -> Self {
        Self(unsafe { web_socket_new(JsObject::string(url)) })
    }

    fn send(&mut self, data: Vec<u8>) {
        unsafe { web_socket_send(self.0.weak(), JsObject::buffer(&data)) }
    }

    fn receive(&mut self) -> Option<WebSocketEvent> {
        let event = unsafe { web_socket_receive(self.0.weak()) };
        if event.is_nil() {
            return None;
        }

        let mut event_type = String::new();
        event.field("type").to_string(&mut event_type);
        match event_type.as_str() {
            "open" => Some(WebSocketEvent::Open),
            "text" => {
                let mut data = String::new();
                event.field("data").to_string(&mut data);
                Some(WebSocketEvent::Text(data))
            }
            "binary" => {
                let mut data = Vec::new();
                event.field("data").to_byte_buffer(&mut data);
                Some(WebSocketEvent::Binary(data))
            }
            "close" => Some(WebSocketEvent::Close),
            "error" => Some(WebSocketEvent::Error),
            _ => None,
        }
    }
}

impl Drop for WasmWebSocket {
    fn drop(&mut self) {
        unsafe { web_socket_close(self.0.weak()) }
    }
}
