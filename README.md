# WebSocket
A simple and efficient "fake" WebSocket server built using Rust because I can.

## Why Does This Exist?
To move data through places that aren't built for this and shouldn't be used like one, *but can and will be because why not? :D*

## How Does This Work?
It runs an asynchronous loop that accepts each TCP connection, discards the HTTP headers, connects to the backend TCP server, sends 101 Switching Protocols, and establishes a bidirectional connection between the client and the backend.

## Design Choices
1. Async loop over threads per connection: easier to understand and manage.
2. `tokio-splice` in addition to `tokio`: No copying buffers into user space.
3. Improper error handling/formatting: who cares about that? Just panic.
4. Rust: cool, and the code is simple.

## But, but, the Code Has Bugs / Is Ugly / Etc.
Pull requests are always welcome.