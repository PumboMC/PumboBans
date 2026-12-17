//! PumboBans for the Pumpkin server.
//!
//! All rules live in `pumbo-bans-core`; this crate translates Pumpkin events
//! (pre-login, join, chat, commands, inter-plugin messages) into calls of the
//! core and carries out what it returns. [`setup`] holds the parts that do not
//! need the host (config template, messages, permission nodes on Pumpkin) and is
//! tested natively; `plugin` is the WebAssembly glue.

pub mod setup;

#[cfg(target_arch = "wasm32")]
mod plugin;
