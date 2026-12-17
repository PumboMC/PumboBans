//! Thin helpers over the Pumpkin plugin API (API 0.2 of Pumpkin 0.3.0), and
//! carrying out the core's effects.
//!
//! The helpers that make an `async` host call are `async` too: while one waits,
//! the server can run other code of this plugin, so none of them may be called
//! with the plugin state taken (see `state`).

use std::sync::{Arc, Mutex};

use pumbo_bans_core::commands::Online;
use pumbo_bans_core::effects::{AdminRequest, Audience, Effect};
use pumbo_common::command::permission;
use pumbo_common::id::{Uuid, parse_ip};
use pumbo_common::rich::{Click, Segment, Text};
use pumbo_common::text::{Color, Named};

pub use pumpkin_plugin_api::command::{
    Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, CommandSuggestion, CommandSuggestions,
    ConsumedArgs, StringType, SuggestionRequest,
};
pub use pumpkin_plugin_api::commands::{CommandHandler, CommandSuggestionHandler};
pub use pumpkin_plugin_api::common::{NamedColor, RgbColor};
pub use pumpkin_plugin_api::events::{
    AsyncPlayerPreLoginEvent, EventHandler, EventPriority, EventRef, PlayerChatEvent, PlayerCommandPreprocessEvent,
    PlayerJoinEvent,
};
pub use pumpkin_plugin_api::logging::{LogLevel, log};
pub use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
pub use pumpkin_plugin_api::player::{
    BedrockDisconnectReason, BedrockKickOptions, JavaKickOptions, SocketTeardownPolicy,
};
pub use pumpkin_plugin_api::scheduler;
pub use pumpkin_plugin_api::text::TextComponent;
pub use pumpkin_plugin_api::{Context, Player, Plugin, PluginMetadata, Server, permissions, register_plugin};

use crate::setup::pumpkin_node;

/// The server handle from `on_load`, for calls that do not get one
/// (inter-plugin messages). A shared handle, so a call is awaited with the
/// lock released.
static SERVER: Mutex<Option<Arc<Server>>> = Mutex::new(None);

pub fn remember_server(server: Option<Server>) {
    if let Ok(mut g) = SERVER.try_lock() {
        *g = server.map(Arc::new);
    }
}

/// The remembered server handle.
pub fn server() -> Option<Arc<Server>> {
    SERVER.try_lock().ok().and_then(|g| g.clone())
}

pub fn info(msg: &str) {
    log(LogLevel::Info, msg);
}

pub fn warn(msg: &str) {
    log(LogLevel::Warn, msg);
}

pub fn error(msg: &str) {
    log(LogLevel::Error, msg);
}

/// A component from rich text: one child per segment, lines joined with line
/// breaks, click and hover actions kept.
pub fn component(t: &Text) -> TextComponent {
    let mut root = TextComponent::text("");
    for (i, line) in t.lines.iter().enumerate() {
        if i > 0 {
            root = root.add_child(TextComponent::text("\n"));
        }
        for seg in &line.segments {
            root = root.add_child(segment(seg));
        }
    }
    root
}

fn named(n: Named) -> NamedColor {
    match n {
        Named::Black => NamedColor::Black,
        Named::DarkBlue => NamedColor::DarkBlue,
        Named::DarkGreen => NamedColor::DarkGreen,
        Named::DarkAqua => NamedColor::DarkAqua,
        Named::DarkRed => NamedColor::DarkRed,
        Named::DarkPurple => NamedColor::DarkPurple,
        Named::Gold => NamedColor::Gold,
        Named::Gray => NamedColor::Gray,
        Named::DarkGray => NamedColor::DarkGray,
        Named::Blue => NamedColor::Blue,
        Named::Green => NamedColor::Green,
        Named::Aqua => NamedColor::Aqua,
        Named::Red => NamedColor::Red,
        Named::LightPurple => NamedColor::LightPurple,
        Named::Yellow => NamedColor::Yellow,
        Named::White => NamedColor::White,
    }
}

fn segment(seg: &Segment) -> TextComponent {
    let mut c = TextComponent::text(&seg.text);
    match seg.style.color {
        Some(Color::Named(n)) => c = c.color_named(named(n)),
        Some(Color::Rgb(v)) => c = c.color_rgb(RgbColor { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 }),
        None => {}
    }
    // Segments are siblings under an unstyled root, so only set what is on.
    let st = seg.style;
    if st.bold {
        c = c.bold(true);
    }
    if st.italic {
        c = c.italic(true);
    }
    if st.underlined {
        c = c.underlined(true);
    }
    if st.strikethrough {
        c = c.strikethrough(true);
    }
    if st.obfuscated {
        c = c.obfuscated(true);
    }
    match &seg.click {
        Some(Click::Suggest(cmd)) => c = c.click_suggest_command(cmd),
        Some(Click::Run(cmd)) => c = c.click_run_command(cmd),
        Some(Click::Copy(t)) => c = c.click_copy_to_clipboard(t),
        Some(Click::Url(u)) => c = c.click_open_url(u),
        None => {}
    }
    if let Some(hover) = &seg.hover {
        c = c.hover_show_text(component(hover));
    }
    c
}

pub fn uuid_of(player: &Player) -> Uuid {
    let id = player.get_id();
    Uuid::from_high_low(id.high, id.low)
}

pub fn api_uuid(u: Uuid) -> pumpkin_plugin_api::uuid::Uuid {
    let (high, low) = u.high_low();
    pumpkin_plugin_api::uuid::Uuid { high, low }
}

pub fn send(player: &Player, t: &Text) {
    if !t.is_empty() {
        player.send_system_message(component(t), false);
    }
}

pub async fn kick(player: &Player, screen: &Text) {
    if let Some(java) = player.as_java() {
        java.kick(JavaKickOptions {
            reason: component(screen),
            log_to_console: false,
            teardown_policy: SocketTeardownPolicy::Graceful,
        })
        .await;
    } else if let Some(bedrock) = player.as_bedrock() {
        let plain = screen.plain();
        bedrock
            .kick(BedrockKickOptions {
                reason: BedrockDisconnectReason::Kicked,
                message: plain.clone(),
                skip_message: false,
                filtered_message: plain,
                log_to_console: false,
                teardown_policy: SocketTeardownPolicy::Graceful,
            })
            .await;
    }
}

/// Snapshot of the online players. `exempt_for` names players whose
/// exemption permissions are checked (the command's target).
pub async fn online(server: &Server, exempt_for: &[String]) -> Vec<Online> {
    let mut online = Vec::new();
    for p in server.get_all_players() {
        let name = p.get_name();
        let exempt =
            if exempt_for.iter().any(|t| t.eq_ignore_ascii_case(&name)) { exemptions(&p).await } else { Vec::new() };
        online.push(Online {
            uuid: uuid_of(&p),
            ip: parse_ip(&p.get_ip()),
            locale: Some(p.get_locale()),
            name,
            exempt,
        });
    }
    online
}

/// Exemption permissions a player has right now.
pub async fn exemptions(player: &Player) -> Vec<pumbo_bans_core::Kind> {
    let mut exempt = Vec::new();
    for k in pumbo_bans_core::Kind::ALL {
        if player.has_permission(pumpkin_node(&pumbo_bans_core::commands::exempt_node(k))).await {
            exempt.push(k);
        }
    }
    exempt
}

/// Where replies of a command go.
pub enum Sink<'a> {
    Sender(&'a CommandSender),
    /// Nobody (inter-plugin requests).
    None,
}

impl Sink<'_> {
    /// Players get components, the console plain text.
    pub fn send(&self, t: &Text) {
        if t.is_empty() {
            return;
        }
        if let Sink::Sender(s) = self {
            match s.as_player() {
                Some(p) => send(&p, t),
                None => s.send_message(TextComponent::text(&t.plain())),
            }
        }
    }
}

/// Carries out effects. Admin requests are returned for the caller.
pub async fn apply(server: &Server, sink: &Sink<'_>, effects: Vec<Effect>) -> Vec<AdminRequest> {
    let mut admin = Vec::new();
    for e in effects {
        match e {
            Effect::Reply(t) => sink.send(&t),
            Effect::Kick { uuid, screen } => {
                if let Some(p) = server.get_player_by_uuid(api_uuid(uuid)) {
                    kick(&p, &screen).await;
                }
            }
            Effect::Tell { uuid, message } => {
                if let Some(p) = server.get_player_by_uuid(api_uuid(uuid)) {
                    send(&p, &message);
                }
            }
            Effect::Notify { message, silent, except, audience } => {
                notify(server, &message, silent, except, audience).await;
            }
            Effect::Log(line) => info(&format!("PumboBans: {line}")),
            Effect::Admin(req) => admin.push(req),
            // Pumpkin has no events between plugins yet (spec §18).
            Effect::Placed(_) | Effect::Lifted(_) => {}
        }
    }
    admin
}

/// Sends a staff message to everyone online with the notify permission.
pub async fn notify(server: &Server, message: &Text, silent: bool, except: Option<Uuid>, audience: Audience) {
    let id = pumbo_bans_core::ID;
    let node = match audience {
        Audience::Punishments => pumpkin_node(&permission(id, "notify")),
        Audience::Alts => pumpkin_node(&permission(id, "notify.alts")),
    };
    let silent_node = pumpkin_node(&permission(id, "notify.silent"));
    for p in server.get_all_players() {
        if Some(uuid_of(&p)) == except {
            continue;
        }
        if p.has_permission(node.clone()).await && (!silent || p.has_permission(silent_node.clone()).await) {
            send(&p, message);
        }
    }
}
