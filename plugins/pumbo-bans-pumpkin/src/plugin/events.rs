//! Event handlers: ban check before the player enters the world, mutes in chat
//! and commands, exemption snapshot on join.
//!
//! A handler writes its answer into the event (cancelled, the kick message)
//! before its first await, so the answer stands whatever runs while it waits;
//! the effects come after.

use pumbo_bans_core::effects::Audience;
use pumbo_bans_core::engine::{LoginDecision, Subject};
use pumbo_bans_core::render;
use pumbo_common::clock::now_ms;
use pumbo_common::id::{Uuid, parse_ip};
use pumbo_common::rich::Text;

use super::host::{
    self, AsyncPlayerPreLoginEvent, EventHandler, EventRef, PlayerChatEvent, PlayerCommandPreprocessEvent,
    PlayerJoinEvent, Server, component,
};
use super::state;

/// A login while the plugin is busy (a nested call) is refused with the
/// `kick-busy` screen: refusing is the safe answer.
pub struct PreLogin;

impl EventHandler<AsyncPlayerPreLoginEvent> for PreLogin {
    async fn handle(&self, server: Server, event: EventRef<'_, AsyncPlayerPreLoginEvent>) {
        let Ok(e) = event.get() else { return };
        let name = e.player_name.clone();
        let ip = parse_ip(&e.ip_address);
        let now = now_ms();
        let decision = match Uuid::parse(&e.player_uuid) {
            Some(uuid) => state::with(|s| s.engine.check_login(uuid, &name, ip, now)),
            // Without a UUID nothing can be checked properly; fall back to the name.
            None => state::with(|s| {
                let found = s.engine.find_active(
                    pumbo_bans_core::Kind::Ban,
                    &Subject { uuid: None, name: Some(name.clone()), ip },
                    now,
                );
                match found {
                    Ok(Some(p)) => LoginDecision::Deny {
                        screen: render::ban_screen(s.engine.lang(), &s.engine.cfg, &p, now),
                        punishment: Some(Box::new(p)),
                    },
                    _ => LoginDecision::Allow { alt_notice: None },
                }
            }),
        };
        let refuse = |screen: &Text| {
            let _ = event.update(|e| {
                e.cancelled = true;
                e.kick_message = component(screen);
            });
        };
        match decision {
            Some(LoginDecision::Deny { screen, punishment }) => {
                refuse(&screen);
                if let Some(p) = punishment {
                    host::info(&format!("PumboBans: {name} refused, banned (#{})", p.id));
                }
            }
            Some(LoginDecision::Allow { alt_notice: Some(notice) }) => {
                host::notify(&server, &notice, false, None, Audience::Alts).await;
            }
            Some(LoginDecision::Allow { alt_notice: None }) => {}
            None => refuse(&state::busy().join),
        }
    }
}

pub struct Join;

impl EventHandler<PlayerJoinEvent> for Join {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(e) = event.get() else { return };
        let player = &e.player;
        // Asked before the state is taken: the answers are awaited.
        let exempt = host::exemptions(player).await;
        let uuid = host::uuid_of(player);
        let name = player.get_name();
        let locale = Some(player.get_locale());
        let result = state::with(|s| s.engine.note_join(uuid, &name, exempt, locale, now_ms()));
        if let Some(Err(err)) = result {
            host::warn(&format!("PumboBans: cannot store exemptions of {name}: {err}"));
        }
    }
}

/// The active mute of a player and the line to show, if muted.
fn muted_line(player: &host::Player) -> Option<Text> {
    let uuid = host::uuid_of(player);
    let name = player.get_name();
    let ip = parse_ip(&player.get_ip());
    let locale = player.get_locale();
    let now = now_ms();
    state::with(|s| {
        let p = s.engine.mute_for(&Subject::new(uuid, &name, ip), now)?;
        let lang = s.engine.lang_for(Some(&locale));
        Some(render::muted(&s.engine.look, lang, &s.engine.cfg, &p, now))
    })
    .flatten()
}

pub struct Chat;

impl EventHandler<PlayerChatEvent> for Chat {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(e) = event.get() else { return };
        if let Some(line) = muted_line(&e.player) {
            // Cancelled chat is neither sent nor written to the server log.
            let _ = event.update(|e| e.cancelled = true);
            host::send(&e.player, &line);
        }
    }
}

/// A command a player typed, before the server runs it (Pumpkin 0.3.0's
/// `PlayerCommandSendEvent` is the command list sent to the client).
pub struct PlayerCommand;

impl EventHandler<PlayerCommandPreprocessEvent> for PlayerCommand {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerCommandPreprocessEvent>) {
        let Ok(e) = event.get() else { return };
        let blocked = state::with(|s| s.engine.cfg.is_blocked_for_muted(&e.command)).unwrap_or(false);
        if blocked && let Some(line) = muted_line(&e.player) {
            let _ = event.update(|e| e.cancelled = true);
            host::send(&e.player, &line);
        }
    }
}
