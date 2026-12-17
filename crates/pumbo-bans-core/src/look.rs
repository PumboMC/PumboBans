//! How PumboBans shows itself in chat on a platform: its colours and tag
//! ([`pumbo_common::ui`]), the colour of every kind of punishment, the command
//! its help shows and the help itself, in two pages by purpose.

use pumbo_common::command::Commands;
use pumbo_common::help::{Entry, Help};
use pumbo_common::lang::{COMMON, Lang};
use pumbo_common::rich::{Line, Text};
use pumbo_common::style;
use pumbo_common::text::{Args, Color};
use pumbo_common::ui::{self, Ui};

use crate::commands::{Action, SHORTCUTS, Sender, tree};
use crate::effects::{Effect, Effects};
use crate::model::Kind;

/// Bans and address bans.
pub const BAN: Color = Color::Rgb(0xFF5470);
/// Mutes.
pub const MUTE: Color = Color::Rgb(0xFF9F43);
/// Warnings.
pub const WARN: Color = Color::Rgb(0xFFD93D);
/// A lifted punishment.
pub const LIFT: Color = style::SUCCESS;
/// No punishment.
pub const NONE: Color = style::MUTED;

#[derive(Debug, Clone)]
pub struct Look {
    pub ui: Ui,
    /// The command the help and usage lines show: the first short command
    /// (`/pb`), or `/pumbobans` without one.
    pub root: String,
    /// A permission as the platform writes it (`pumbobans:ban` on Pumpkin).
    pub node: fn(&str) -> String,
    /// Short commands that are not registered (`commands.disabled`).
    pub disabled: Vec<String>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            ui: Ui::new(ui::BANS),
            root: format!("/{}", crate::commands::ALIAS),
            node: str::to_string,
            disabled: Vec::new(),
        }
    }
}

impl Look {
    /// The look of a config: its colours, the first registered short command
    /// (`aliases`) in the help, the switched-off short commands.
    pub fn of(cfg: &crate::BansCfg, aliases: &[String]) -> Self {
        Self {
            ui: Ui::new(ui::BANS).with_colors(&cfg.colors),
            root: format!("/{}", aliases.first().map_or("pumbobans", String::as_str)),
            node: str::to_string,
            disabled: cfg.commands.names.disabled.clone(),
        }
    }

    /// The colour of a kind of punishment; kicks have the plugin's own.
    pub fn color(&self, kind: Kind) -> Color {
        match kind {
            Kind::Ban => BAN,
            Kind::Mute => MUTE,
            Kind::Warn => WARN,
            Kind::Kick => self.ui.palette.light,
        }
    }

    /// A reply to a command: an admin reply in chat, plain text for the console.
    pub fn reply(&self, lang: &Lang, console: bool, text: Text) -> Text {
        if console { self.ui.console(lang, text) } else { self.ui.admin(lang, text) }
    }

    /// Replies and staff notifications as admin replies (with the tag).
    pub fn dress(&self, lang: &Lang, console: bool, fx: Effects) -> Effects {
        Effects(
            fx.0.into_iter()
                .map(|e| match e {
                    Effect::Reply(t) => Effect::Reply(self.reply(lang, console, t)),
                    Effect::Notify { message, silent, except, audience } => {
                        Effect::Notify { message: self.ui.admin(lang, message), silent, except, audience }
                    }
                    other => other,
                })
                .collect(),
        )
    }

    /// The command a click types for a subcommand: its short command
    /// (`/ban`), or `/pb ban` when the short command is switched off.
    pub fn command(&self, sub: &str) -> String {
        match SHORTCUTS.iter().find(|(c, s)| *s == sub && !self.disabled.iter().any(|d| d == c)) {
            Some((c, _)) => format!("/{c}"),
            None => format!("{} {sub}", self.root),
        }
    }
}

/// What PumboBans answers while its state is busy (a rare nested call), from
/// the message file (`error-busy`, `kick-busy`): the platform keeps it outside
/// the state.
#[derive(Debug, Clone)]
pub struct Busy {
    pub chat: Text,
    pub console: Text,
    /// The screen of a refused join.
    pub join: Text,
}

impl Busy {
    pub fn new(look: &Look, lang: &Lang) -> Self {
        let reply = style::error(lang, "error-busy", &Args::new());
        Self {
            chat: look.ui.admin(lang, reply.clone()),
            console: look.ui.console(lang, reply),
            join: Text::parse(&lang.get("kick-busy")),
        }
    }

    /// The reply to a command.
    pub fn reply(&self, console: bool) -> Text {
        if console { self.console.clone() } else { self.chat.clone() }
    }
}

impl Default for Busy {
    /// The built-in English texts, before the files are read.
    fn default() -> Self {
        Self::new(&Look::default(), &Lang::load(&[COMMON, crate::LANG], "en", None).0)
    }
}

/// The punishments, page 1: (subcommand, what the line shows, colour).
const PUNISH: &[(&str, &str, Option<Kind>)] = &[
    ("ban", "<player> [time] [reason]", Some(Kind::Ban)),
    ("tempban", "<player> <time> [reason]", Some(Kind::Ban)),
    ("ipban", "<player|ip> [time] [reason]", Some(Kind::Ban)),
    ("mute", "<player> [time] [reason]", Some(Kind::Mute)),
    ("tempmute", "<player> <time> [reason]", Some(Kind::Mute)),
    ("ipmute", "<player|ip> [time] [reason]", Some(Kind::Mute)),
    ("warn", "<player> [reason]", Some(Kind::Warn)),
    ("kick", "<player> [reason]", Some(Kind::Kick)),
    ("unban", "<player|ip|#id>", None),
    ("unbanip", "<player|ip>", None),
    ("unmute", "<player|ip|#id>", None),
    ("unwarn", "<player|#id>", None),
];

/// Looking up and administration, page 2.
const LOOK_UP: &[&str] = &[
    "history",
    "staffhistory",
    "info",
    "check",
    "warns",
    "alts",
    "banlist",
    "mutelist",
    "reload",
    "import",
    "purge",
    "version",
];

/// The help: the punishments on page 1, their words in the colour of the
/// punishment (so the help is the legend of the colours), looking up and
/// administration on page 2.
pub fn help(look: &Look, lang: &Lang, sender: &Sender, page: usize) -> Text {
    let t: Commands<Action> = tree();
    let ui = &look.ui;
    let mut help = Help::new("PumboBans", ui.palette.light, format!("{} help", look.root))
        .version(env!("CARGO_PKG_VERSION"))
        .section(lang.get("help-section"))
        .root(look.root.clone())
        .per_page(usize::MAX)
        .tag(ui.tag(), Line::parse("&8> "))
        .whole_descriptions()
        .framed()
        .palette(ui.palette)
        .permission_names(look.node);
    let details = |sub: &str| {
        let key = format!("help-{sub}-details");
        if lang.has(&key) { lang.get(&key) } else { String::new() }
    };
    let pages = [lang.get("help-page-punish"), lang.get("help-page-look-up")];
    let mut entry = |name: &str, label: String, color: Option<Color>, page: &str| {
        let Some(sub) = t.subs().iter().find(|s| s.name == name) else { return };
        let command = look.command(name);
        let mut e = Entry::new(command, lang.get(sub.description))
            .args(sub.usage)
            .details(details(name))
            .permission(t.permission(sub))
            .label(label)
            .page(page);
        if let Some(c) = color {
            e = e.color(c);
        }
        help.push(e);
    };
    for (name, shown, kind) in PUNISH {
        let color = kind.map_or(LIFT, |k| look.color(k));
        entry(name, format!("{name} {shown}"), Some(color), &pages[0]);
    }
    for name in LOOK_UP {
        let usage = t.subs().iter().find(|s| s.name == *name).map(|s| s.usage).unwrap_or_default();
        let shown = if usage.is_empty() { (*name).to_string() } else { format!("{name} {usage}") };
        entry(name, shown, None, &pages[1]);
    }
    if sender.console { help.console(lang, |n| sender.has(n)) } else { help.chat(lang, page, |n| sender.has(n)) }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pumbo_common::lang::COMMON;
    use pumbo_common::rich::Click;

    use super::*;
    use crate::commands::permission_nodes;

    #[test]
    fn busy_texts_come_from_the_message_files() {
        let (pl, w) = Lang::load(&[COMMON, crate::LANG], "pl", None);
        assert!(w.is_empty(), "{w:?}");
        let busy = Busy::new(&Look::default(), &pl);
        assert_eq!(busy.chat.plain(), "    • PumboBans jest zajęty, spróbuj ponownie.");
        assert_eq!(busy.console.plain(), "PumboBans jest zajęty, spróbuj ponownie.");
        assert_eq!(busy.join.plain(), "PumboBans jest zajęty, wejdź ponownie.");
        assert_eq!(Busy::default().reply(true).plain(), "PumboBans is busy, please try again.");
    }

    /// B1 and B2 of the chat UI mockups.
    #[test]
    fn help_in_two_pages_with_the_colours_of_the_punishments() {
        let (lang, _) = Lang::load(&[COMMON, crate::LANG], "en", None);
        let (cfg, _) = pumbo_common::config::load::<crate::BansCfg>("");
        let engine = crate::Engine::new(
            cfg,
            crate::render::Langs::single(lang.clone()),
            Ok(crate::store::BansStore::in_memory()),
            "t",
        )
        .0;
        let all: BTreeSet<String> = permission_nodes(&engine).into_iter().collect();
        let sender = Sender::player(pumbo_common::id::Uuid(1), "Admin", all, None);
        let mut look = Look::default();
        let page = help(&look, &lang, &sender, 1);
        assert_eq!(page.lines.len(), 14, "{}", page.plain());
        let ban = &page.lines[1];
        let word = ban.segments.iter().find(|s| s.text.starts_with("ban")).unwrap();
        assert_eq!(word.style.color, Some(BAN));
        assert_eq!(word.click, Some(Click::Suggest("/ban ".into())));
        let hover = word.hover.as_ref().unwrap().plain();
        assert!(hover.starts_with("/ban <player> [time] [reason|#template] [-s] [-f]\n"), "{hover}");
        assert!(page.lines[13].plain().contains("Punish  ◀ 1/2 ▶"));
        let unban = page.lines[9].segments.iter().find(|s| s.text.starts_with("unban")).unwrap();
        assert_eq!(unban.style.color, Some(LIFT));
        // the short command switched off: the click types the subcommand
        look.disabled = vec!["ban".into()];
        let page = help(&look, &lang, &sender, 1);
        let word = page.lines[1].segments.iter().find(|s| s.text.starts_with("ban")).unwrap();
        assert_eq!(word.click, Some(Click::Suggest("/pb ban ".into())));
        let second = help(&look, &lang, &sender, 2);
        assert!(second.lines.last().unwrap().plain().contains("Look up  ◀ 2/2 ▶"));
        assert!(second.lines[1].plain().contains("history <player|ip> [page]"));
    }
}
