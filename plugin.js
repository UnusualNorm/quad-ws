miniquad_add_plugin({
  register_plugin: (importObject) => {
    importObject.env.web_socket_new = (addr) => {
      const socket = new WebSocket(consume_js_object(addr));
      socket.binaryType = "arraybuffer";
      socket.events = [];
      socket.onclose = () => socket.events.push({ type: "close" });
      socket.onerror = () => socket.events.push({ type: "error" });
      socket.onmessage = (event) => {
        if (typeof event.data === "string") {
          socket.events.push({
            type: "text",
            data: new Uint8Array(event.data),
          });
        } else {
          socket.events.push({
            type: "binary",
            data: new Uint8Array(event.data),
          });
        }
      };
      socket.onopen = () => socket.events.push({ type: "open" });
      return js_object(socket);
    };
    importObject.env.web_socket_send = (socket, data) => {
      socket = get_js_object(socket);
      socket.send(consume_js_object(data).buffer);
    };
    importObject.env.web_socket_receive = (socket) => {
      socket = get_js_object(socket);
      if (socket.events.length > 0) {
        return js_object(socket.events.shift());
      }
      return -1;
    };
    importObject.env.web_socket_close = (socket) => {
      socket = get_js_object(socket);
      socket.close();
    };
  },
  on_init: () => {},
  version: 1,
  name: "web_socket",
});
