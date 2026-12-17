//! Plugin state, reachable from every handler.
//!
//! It lives in `static`s, not in `thread_local!`: on wasm32-wasip3 every call
//! into the plugin (an event, a task, a command) runs as a task of its own
//! with fresh thread-locals, so what `on_load` put into a thread-local is gone
//! in the next call.
//!
//! [`with`] takes a plain closure, so the state is never held across an
//! `.await`: while a handler waits for the host, the server can run another
//! handler of this plugin, and that one finds the state free. The locks are
//! only tried, never waited for (waiting would stop the whole plugin): a call
//! that finds the state taken gets `None` and answers as when the plugin is
//! busy. A panic instead would disable the plugin and let everyone in.

use std::sync::Mutex;

use pumbo_bans_core::Engine;
use pumbo_bans_core::look::Busy;

pub struct State {
    pub engine: Engine,
    pub data_dir: String,
    /// When addresses past the retention period were last forgotten.
    pub last_forget_ms: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// The busy texts from the message file, outside the state.
static BUSY: Mutex<Option<Busy>> = Mutex::new(None);

/// Keeps the busy texts of the current messages (at load and reload).
pub fn set_busy(busy: Busy) {
    if let Ok(mut b) = BUSY.try_lock() {
        *b = Some(busy);
    }
}

/// The busy texts; the built-in ones before the files are read.
pub fn busy() -> Busy {
    BUSY.try_lock().ok().and_then(|b| b.clone()).unwrap_or_default()
}

pub fn install(state: State) {
    if let Ok(mut g) = STATE.try_lock() {
        *g = Some(state);
    }
}

/// Drops the state (closes the database, so a reloaded plugin can open it).
pub fn uninstall() {
    if let Ok(mut g) = STATE.try_lock() {
        *g = None;
    }
}

/// Runs `f` with exclusive access to the state; `None` when it is not loaded
/// or taken. Never call the host inside `f`.
pub fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.try_lock().ok().and_then(|mut g| g.as_mut().map(f))
}
