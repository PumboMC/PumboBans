//! Punishments as text, in the shared Pumbo style: the ban screen, replies and
//! notifications with a tone, list lines; and the choice of language per player.

use std::collections::HashMap;
use std::time::Duration;

use pumbo_common::lang::Lang;
use pumbo_common::rich::{Click, Line, Segment, Text};
use pumbo_common::style::{self, Tone};
use pumbo_common::text::{Args, Color, Style, escape, strip};
use pumbo_common::ui;

use crate::config::{BansCfg, EscalationCfg};
use crate::dates::format_date_zoned as format_date;
use crate::look::{LIFT, Look, WARN};
use crate::model::{Actor, Kind, Punishment, Target};

/// Name the console is stored under; shown translated.
pub const CONSOLE: &str = "Console";

/// The loaded languages: the configured default and the others.
#[derive(Debug, Clone)]
pub struct Langs {
    pub default: Lang,
    pub others: HashMap<String, Lang>,
    pub per_player: bool,
}

impl Langs {
    pub fn single(lang: Lang) -> Self {
        Self { default: lang, others: HashMap::new(), per_player: false }
    }

    /// The language for a client locale such as `pl_pl` or `en_US`.
    pub fn for_locale(&self, locale: Option<&str>) -> &Lang {
        if !self.per_player {
            return &self.default;
        }
        let Some(loc) = locale else { return &self.default };
        let code = loc.split(['_', '-']).next().unwrap_or("").to_lowercase();
        if code == self.default.code() {
            return &self.default;
        }
        self.others.get(&code).unwrap_or(&self.default)
    }
}

/// A span in words (`2 days 3 hours`), rounded up to whole seconds so that an
/// active punishment never shows zero.
pub fn duration(lang: &Lang, ms: u64) -> String {
    style::duration(lang, Duration::from_secs(ms.div_ceil(1000)))
}

/// Name of whoever acted, unescaped (`Console` translated).
pub fn actor_name(lang: &Lang, a: &Actor) -> String {
    if a.uuid.is_none() && a.name == CONSOLE { lang.get("console-name") } else { a.name.clone() }
}

/// `ban`, `temporary ban`, `IP ban`, ...
pub fn kind_label(lang: &Lang, p: &Punishment) -> String {
    let key = match (p.kind, &p.target, p.expires.is_some()) {
        (Kind::Ban, Target::Address { .. }, _) => "kind-ipban",
        (Kind::Ban, _, true) => "kind-tempban",
        (Kind::Ban, _, false) => "kind-ban",
        (Kind::Mute, Target::Address { .. }, _) => "kind-ipmute",
        (Kind::Mute, _, true) => "kind-tempmute",
        (Kind::Mute, _, false) => "kind-mute",
        (Kind::Warn, _, _) => "kind-warn",
        (Kind::Kick, _, _) => "kind-kick",
    };
    lang.get(key)
}

/// Label of a kind without a punishment (`has no active ban`).
pub fn plain_kind(lang: &Lang, kind: Kind) -> String {
    lang.get(match kind {
        Kind::Ban => "kind-ban",
        Kind::Mute => "kind-mute",
        Kind::Warn => "kind-warn",
        Kind::Kick => "kind-kick",
    })
}

/// `banned`, `IP-banned`, `muted`, ... for `{action}`.
fn action_label(lang: &Lang, p: &Punishment) -> String {
    let ip = matches!(p.target, Target::Address { .. });
    lang.get(match (p.kind, ip) {
        (Kind::Ban, true) => "action-ipban",
        (Kind::Ban, false) => "action-ban",
        (Kind::Mute, true) => "action-ipmute",
        (Kind::Mute, false) => "action-mute",
        (Kind::Warn, _) => "action-warn",
        (Kind::Kick, _) => "action-kick",
    })
}

/// ` for 7 days` / ` permanently` for bans and mutes; nothing for warnings and kicks.
fn length_phrase(lang: &Lang, p: &Punishment) -> String {
    match (p.kind, p.length()) {
        (Kind::Ban | Kind::Mute, Some(ms)) => {
            lang.format("length-for", &Args::new().with("length", style::value(duration(lang, ms))))
        }
        (Kind::Ban | Kind::Mute, None) => lang.get("length-permanent"),
        _ => String::new(),
    }
}

pub fn remaining_text(lang: &Lang, p: &Punishment, now: u64) -> String {
    match p.remaining(now) {
        Some(ms) => duration(lang, ms),
        None => lang.get("time-permanent"),
    }
}

pub fn expires_text(lang: &Lang, cfg: &BansCfg, p: &Punishment) -> String {
    match p.expires {
        Some(e) => format_date(e, cfg.notifications.timezone_offset_minutes),
        None => lang.get("date-never"),
    }
}

/// The reason as typed (unescaped), or the "no reason" text.
pub fn reason_raw(lang: &Lang, p: &Punishment) -> String {
    if p.reason.trim().is_empty() { lang.get("no-reason") } else { p.reason.clone() }
}

pub fn status(lang: &Lang, p: &Punishment, now: u64) -> String {
    if let Some(r) = &p.revoked {
        return lang.format("status-revoked", &Args::new().with("by", escape(&actor_name(lang, &r.by))));
    }
    if !p.kind.is_lasting() {
        return lang.get("status-done");
    }
    if !p.is_active(now) {
        return lang.get("status-expired");
    }
    match p.remaining(now) {
        Some(ms) => lang.format("status-active", &Args::new().with("remaining", duration(lang, ms))),
        None => lang.get("status-active-permanent"),
    }
}

/// Placeholders as escaped plain text, for screens and list lines that carry
/// their own colours.
pub fn plain_args(lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Args {
    Args::new()
        .with("id", p.id)
        .with("kind", kind_label(lang, p))
        .with("target", escape(&p.target_label()))
        .with("operator", escape(&actor_name(lang, &p.operator)))
        .with("reason", escape(&reason_raw(lang, p)))
        .with("length", length_phrase(lang, p))
        .with("remaining", remaining_text(lang, p, now))
        .with("expires", expires_text(lang, cfg, p))
        .with("date", format_date(p.created, cfg.notifications.timezone_offset_minutes))
        .with("status", status(lang, p, now))
}

/// Placeholders for one-line messages, which colour the values themselves.
pub fn value_args(lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Args {
    let silent = if p.silent { lang.get("notify-silent-tag") } else { String::new() };
    plain_args(lang, cfg, p, now).with("action", action_label(lang, p)).with("silent", silent)
}

/// The disconnect screen of a banned player, several lines.
pub fn ban_screen(lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let url = cfg.notifications.appeal_url.trim();
    let appeal = if url.is_empty() {
        String::new()
    } else {
        lang.format("screen-appeal", &Args::new().with("url", escape(url)))
    };
    let key = if p.is_permanent() { "screen-ban-permanent" } else { "screen-ban" };
    Text::parse(&lang.format(key, &plain_args(lang, cfg, p, now).with("appeal", appeal)))
}

pub fn kick_screen(lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    Text::parse(&lang.format("screen-kick", &plain_args(lang, cfg, p, now)))
}

pub fn unavailable_screen(lang: &Lang) -> Text {
    Text::parse(&lang.get("screen-unavailable"))
}

/// A one-line message about a punishment with a tone (`player-muted`, `notify-punish`).
pub fn about(lang: &Lang, cfg: &BansCfg, tone: Tone, key: &str, p: &Punishment, now: u64) -> Text {
    style::message(lang, tone, key, &value_args(lang, cfg, p, now))
}

/// A list line (`history-line`, `list-line`, `info-line`) with its own colours.
pub fn line(lang: &Lang, cfg: &BansCfg, key: &str, p: &Punishment, now: u64) -> Line {
    Line::parse(&lang.format(key, &plain_args(lang, cfg, p, now)))
}

/// A text in `color`, for a message argument.
fn paint(text: &str, color: Color) -> String {
    format!("{}{}&r", style::code(color), escape(text))
}

/// The capitalized verb of a reply (`Banned`).
fn done_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Ban => "done-ban",
        Kind::Mute => "done-mute",
        Kind::Warn => "done-warn",
        Kind::Kick => "done-kick",
    }
}

/// The verb of a lifted punishment (`unbanned`).
fn lift_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Ban => "action-unban",
        Kind::Mute => "action-unmute",
        _ => "action-unwarn",
    }
}

/// Placeholders of a line about a punishment: values white, the verb in the
/// colour of the punishment; every placeholder of the older texts stays.
pub fn event_args(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Args {
    let color = look.color(p.kind);
    value_args(lang, cfg, p, now)
        .with("target", style::value(p.target_label()))
        .with("operator", style::value(actor_name(lang, &p.operator)))
        .with("reason", style::value(reason_raw(lang, p)))
        .with("action", paint(&action_label(lang, p), color))
        .with("done", paint(&lang.get(done_key(p.kind)), color))
        .with("what", paint(&kind_label(lang, p), color))
        .with("state", paint(&lang.get(if p.kind == Kind::Ban { "state-ban" } else { "state-mute" }), color))
        .with("prefix", "")
}

/// The first line of message `key`, grey, without the prefix.
fn sentence(lang: &Lang, key: &str, args: &Args) -> Line {
    let text = Text::parse_with(&lang.format(key, args), Style::colored(style::INFO));
    text.lines.into_iter().next().unwrap_or_default()
}

/// The tooltip of a line about a punishment: its card.
pub fn card_hover(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let labels = look.ui.palette.labels;
    let row = |key: &str, value: String| {
        Line::from(Segment::colored(format!("{}: ", lang.get(key)), labels)).with(Segment::colored(value, style::VALUE))
    };
    let title = Line::from(Segment::colored(lang.get(card_key(p.kind)), look.color(p.kind)))
        .with(Segment::colored(format!(" #{}", p.id), style::VALUE));
    let mut text = Text::from(title);
    text.push(row("card-player", p.victim_name.clone().unwrap_or_else(|| p.target_label())));
    text.push(row("card-by", actor_name(lang, &p.operator)));
    if p.kind.is_lasting() {
        text.push(row("card-length", p.length().map_or_else(|| lang.get("time-permanent"), |ms| duration(lang, ms))));
        text.push(row("card-until", expires_text(lang, cfg, p)));
    }
    text.push(row("card-given", format_date(p.created, cfg.notifications.timezone_offset_minutes)));
    text.push(row("card-server", if p.scope == "*" { lang.get("scope-global") } else { p.scope.clone() }));
    text.push(row("card-reason", reason_raw(lang, p)));
    text.push(Line::new());
    text.push(Line::from(Segment::new(lang.get("view-click-show"), Style::colored(style::MUTED).italicized())));
    let _ = now;
    text
}

/// `Ban`, `Mute`, ... as the title of a card.
pub fn card_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Ban => "card-ban",
        Kind::Mute => "card-mute",
        Kind::Warn => "card-warn",
        Kind::Kick => "card-kick",
    }
}

/// A line about a punishment: the strip in `color`, the sentence, then the
/// reason (`with_reason`), `silent` and the number, apart with ` · `; a click
/// shows the card, the tooltip has it already.
#[allow(clippy::too_many_arguments)]
fn event(
    look: &Look,
    lang: &Lang,
    cfg: &BansCfg,
    p: &Punishment,
    now: u64,
    color: Color,
    sentence: Line,
    with_reason: bool,
    silent: bool,
) -> Text {
    let mut strip = ui::strip(color);
    strip.text.push(' ');
    let mut line = Line::from(strip).append(sentence);
    let sep = || Segment::colored(" · ", style::MUTED);
    if with_reason && !p.reason.trim().is_empty() {
        line = line.with(sep()).with(Segment::colored(p.reason.clone(), style::VALUE));
    }
    if silent {
        line = line.with(sep()).with(Segment::colored(lang.get("notify-silent"), style::INFO));
    }
    line = line.with(sep()).with(Segment::colored(format!("#{}", p.id), style::INFO));
    let line = line
        .on_click(Click::Run(format!("{} info #{}", look.root, p.id)))
        .on_hover(card_hover(look, lang, cfg, p, now));
    Text::from(line)
}

/// Staff notification of a new punishment (`notify-punish`).
pub fn notify_punish(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let s = sentence(lang, "notify-punish", &event_args(look, lang, cfg, p, now));
    event(look, lang, cfg, p, now, look.color(p.kind), s, true, p.silent)
}

/// The reply to whoever placed the punishment (`reply-punish`).
pub fn punished(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let s = sentence(lang, "reply-punish", &event_args(look, lang, cfg, p, now));
    event(look, lang, cfg, p, now, look.color(p.kind), s, true, p.silent)
}

/// Staff notification that a punishment was lifted, in green.
pub fn notify_revoke(
    look: &Look,
    lang: &Lang,
    cfg: &BansCfg,
    p: &Punishment,
    by: &Actor,
    silent: bool,
    now: u64,
) -> Text {
    let tag = if silent { lang.get("notify-silent-tag") } else { String::new() };
    let args = event_args(look, lang, cfg, p, now)
        .with("operator", style::value(actor_name(lang, by)))
        .with("action", paint(&lang.get(lift_key(p.kind)), LIFT))
        .with("silent", tag);
    event(look, lang, cfg, p, now, LIFT, sentence(lang, "notify-revoke", &args), false, silent)
}

/// Staff notification of the punishment that enough warnings bring.
pub fn notify_escalation(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, count: usize, now: u64) -> Text {
    let args = event_args(look, lang, cfg, p, now).with("count", style::value(count));
    event(look, lang, cfg, p, now, look.color(p.kind), sentence(lang, "notify-escalation", &args), false, p.silent)
}

/// The step of `warnings.escalation` the next warnings lead to: the lowest
/// one at or above `count`.
pub fn next_step(cfg: &BansCfg, count: usize) -> Option<&EscalationCfg> {
    cfg.warnings.escalation.iter().filter(|e| e.count as usize >= count.max(1)).min_by_key(|e| e.count)
}

/// The active warnings as squares up to the next step: `■■■ 2 of 3`.
pub fn warn_squares(lang: &Lang, cfg: &BansCfg, count: usize) -> Option<Line> {
    let step = next_step(cfg, count)?;
    let of = lang.format("warns-of", &Args::new().arg(style::value(count)).arg(style::value(step.count)));
    Some(
        ui::meter(&[WARN], count as u64, u64::from(step.count), step.count)
            .with(Segment::new(" ", Style::default()))
            .append(Line::parse_with(&of, Style::colored(style::INFO))),
    )
}

/// `line` with ` · reason` (when there is one) and, with `id`, ` · #id` after it.
fn with_reason_and_id(lang: &Lang, p: &Punishment, line: Line, id: bool) -> Line {
    let sep = || Segment::colored(" · ", style::MUTED);
    let mut line = line;
    if !p.reason.trim().is_empty() {
        line = line.with(sep()).with(Segment::colored(reason_raw(lang, p), style::VALUE));
    }
    if id {
        line = line.with(sep()).with(Segment::colored(format!("#{}", p.id), style::INFO));
    }
    line
}

/// What a warned player sees: the dot in the warning colour, who warned, the
/// reason, the warnings as squares up to the next step.
pub fn warned(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, count: usize, now: u64) -> Text {
    let args = event_args(look, lang, cfg, p, now).with("count", count);
    let mut line = with_reason_and_id(lang, p, sentence(lang, "player-warned", &args), false);
    if let Some(squares) = warn_squares(lang, cfg, count) {
        line = line.with(Segment::colored(" · ", style::MUTED)).append(squares);
    }
    look.ui.player_dot(lang, Text::from(line), look.color(p.kind))
}

/// What a player sees when they are muted.
pub fn mute_notice(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let line = sentence(lang, "player-mute-notice", &event_args(look, lang, cfg, p, now));
    look.ui.player_dot(lang, Text::from(with_reason_and_id(lang, p, line, true)), look.color(p.kind))
}

/// What a muted player sees when they try to talk.
pub fn muted(look: &Look, lang: &Lang, cfg: &BansCfg, p: &Punishment, now: u64) -> Text {
    let key = if p.is_permanent() { "player-muted-permanent" } else { "player-muted" };
    let args = event_args(look, lang, cfg, p, now).with("remaining", style::value(remaining_text(lang, p, now)));
    let line = with_reason_and_id(lang, p, sentence(lang, key, &args), true);
    look.ui.player_dot(lang, Text::from(line), look.color(p.kind))
}

/// What a player sees when their mute is lifted, in green.
pub fn unmuted(look: &Look, lang: &Lang) -> Text {
    let args = Args::new().with("action", paint(&lang.get("action-lifted"), LIFT)).with("prefix", "");
    look.ui.player_dot(lang, Text::from(sentence(lang, "player-unmuted", &args)), LIFT)
}

/// A message for the server log and for other plugins: plain text without
/// the chat prefix, the tag and the strip.
pub fn log_line(lang: &Lang, text: &Text) -> String {
    let prefix = strip(&lang.get("prefix"));
    let plain = text.plain();
    let plain = plain.strip_prefix("[PB] ").unwrap_or(&plain);
    let plain = plain.strip_prefix("▌ ").unwrap_or(plain);
    plain.strip_prefix(prefix.as_str()).unwrap_or(plain).to_string()
}

#[cfg(test)]
mod tests {
    use pumbo_common::id::{Cidr, Uuid};
    use pumbo_common::lang::{Bundle, COMMON};

    use super::*;
    use crate::LANG;
    use crate::look::{LIFT, Look};

    const DAY: u64 = 86_400_000;
    const PREFIX: Bundle = Bundle { name: "test", files: &[("en", "prefix: \"P » \""), ("pl", "prefix: \"P » \"")] };

    fn en() -> Lang {
        Lang::load(&[COMMON, LANG, PREFIX], "en", None).0
    }

    fn pl() -> Lang {
        Lang::load(&[COMMON, LANG, PREFIX], "pl", None).0
    }

    fn ban(expires: Option<u64>) -> Punishment {
        Punishment {
            id: 42,
            kind: Kind::Ban,
            target: Target::player(Uuid(1)),
            victim_name: Some("Steve".into()),
            victim_uuid: None,
            operator: Actor::console(CONSOLE),
            reason: "Using &4x-ray".into(),
            created: 0,
            expires,
            silent: false,
            template: None,
            scope: "*".into(),
            revoked: None,
            source: None,
        }
    }

    #[test]
    fn ban_screen_has_everything() {
        let lang = en();
        let mut cfg = BansCfg::default();
        cfg.notifications.appeal_url = "https://example.org/appeal".into();
        let screen = ban_screen(&lang, &cfg, &ban(Some(7 * DAY)), DAY);
        let s = screen.plain();
        assert!(s.contains("Reason: Using &4x-ray"), "{s}");
        assert!(s.contains("Banned by: Console"));
        assert!(s.contains("Time left: 6 days"));
        assert!(s.contains("Until: 1970-01-08 00:00 UTC"));
        assert!(s.contains("#42"));
        assert!(s.contains("Appeal: https://example.org/appeal"));
        assert!(screen.lines.len() >= 7, "{screen:?}");
        let perm = ban_screen(&lang, &BansCfg::default(), &ban(None), 0).plain();
        assert!(perm.contains("permanently"));
        assert!(!perm.contains("Appeal"));
        let pl = ban_screen(&pl(), &BansCfg::default(), &ban(Some(2 * DAY + 3 * 3_600_000)), 0).plain();
        assert!(pl.contains("Pozostało: 2 dni 3 godziny"), "{pl}");
    }

    #[test]
    fn labels() {
        let lang = en();
        let mut p = ban(Some(2 * 3_600_000));
        assert_eq!(kind_label(&lang, &p), "temporary ban");
        assert_eq!(length_phrase(&lang, &p), " for &f2 hours&r");
        p.expires = None;
        assert_eq!(kind_label(&lang, &p), "ban");
        assert_eq!(length_phrase(&lang, &p), " permanently");
        p.kind = Kind::Warn;
        assert_eq!(length_phrase(&lang, &p), "");
        p.kind = Kind::Mute;
        p.target = Target::Address { net: Cidr::parse("1.2.3.4").unwrap() };
        p.victim_name = None;
        assert_eq!(kind_label(&lang, &p), "IP mute");
        assert_eq!(duration(&lang, 400), "1 second");
        assert_eq!(duration(&pl(), 22 * 60_000), "22 minuty");
    }

    /// B3 of the chat UI mockups: the strip and the verb in the colour of the
    /// punishment, grey words, white values, the reason and the number after
    /// them; a click shows the punishment, the tooltip is its card.
    #[test]
    fn lines_about_a_punishment() {
        let lang = en();
        let cfg = BansCfg::default();
        let look = Look::default();
        let mut p = ban(None);
        p.silent = true;
        p.operator = Actor::player(Uuid(2), "Qhash");
        let n = notify_punish(&look, &lang, &cfg, &p, 0);
        assert_eq!(n.plain(), "▌ Qhash banned Steve permanently · Using &4x-ray · silent · #42");
        assert_eq!(log_line(&lang, &n), "Qhash banned Steve permanently · Using &4x-ray · silent · #42");
        let seg = |t: &str| n.lines[0].segments.iter().find(|s| s.text == t).unwrap_or_else(|| panic!("{t}: {n:?}"));
        assert_eq!(seg("▌ ").style.color, Some(crate::look::BAN));
        assert_eq!(seg("banned").style.color, Some(crate::look::BAN));
        for t in ["Qhash", "Steve", "Using &4x-ray"] {
            assert_eq!(seg(t).style.color, Some(style::VALUE), "{t}");
        }
        assert_eq!(seg(" ").style.color, Some(style::INFO));
        assert_eq!(seg("#42").style.color, Some(style::INFO));
        assert!(n.lines[0].segments.iter().all(|s| s.style.color != Some(style::SUCCESS)), "a ban is not green");
        for s in &n.lines[0].segments {
            assert_eq!(s.click, Some(Click::Run("/pb info #42".into())));
            let hover = s.hover.as_ref().map(Text::plain).unwrap_or_default();
            assert!(hover.starts_with("Ban #42\nPlayer: Steve\nBy: Qhash\nLength: permanent\nUntil: never"), "{hover}");
            assert!(
                hover.contains("Server: all servers") && hover.ends_with("Reason: Using &4x-ray\n\nClick to show"),
                "{hover}"
            );
        }
        let mut t = ban(Some(7 * DAY));
        t.target = Target::Address { net: Cidr::parse("1.2.3.4").unwrap() };
        t.victim_name = None;
        assert_eq!(punished(&look, &lang, &cfg, &t, 0).plain(), "▌ Banned 1.2.3.4 for 7 days · Using &4x-ray · #42");
        let r = notify_revoke(&look, &lang, &cfg, &p, &Actor::player(Uuid(3), "Mod"), false, 0);
        assert_eq!(r.plain(), "▌ Mod unbanned Steve · #42");
        assert_eq!(r.lines[0].segments[0].style.color, Some(LIFT));
        let n = notify_punish(&look, &pl(), &cfg, &ban(Some(3_600_000)), 0);
        assert_eq!(n.plain(), "▌ Konsola banuje Steve, czas: 1 godzina · Using &4x-ray · #42");
        let mut kick = ban(None);
        kick.kind = Kind::Kick;
        let hover = notify_punish(&look, &lang, &cfg, &kick, 0).lines[0].segments[2].hover.clone().unwrap().plain();
        assert!(!hover.contains("Length"), "{hover}");
    }

    /// B4 and B10 of the chat UI mockups: what the punished player sees.
    #[test]
    fn what_the_punished_player_sees() {
        let look = Look::default();
        let cfg = BansCfg::default();
        // no prefix of the server's own: the dot
        let bare = |code: &str| Lang::load(&[COMMON, LANG], code, None).0;
        for lang in [bare("en"), bare("pl")] {
            let mut mute = ban(Some(30 * DAY));
            mute.kind = Kind::Mute;
            mute.operator = Actor::player(Uuid(2), "SixteenCharsName");
            mute.reason = "spam".into();
            for t in [mute_notice(&look, &lang, &cfg, &mute, 0), muted(&look, &lang, &cfg, &mute, 0)] {
                let line = &t.lines[0];
                assert!(line.width() <= pumbo_common::rich::CHAT_WIDTH, "{} px: {}", line.width(), line.plain());
                assert!(!line.plain().contains('▌') && !line.plain().contains("[PB]"), "{}", line.plain());
                let dot = line.segments.iter().find(|s| s.text == "• ").unwrap();
                assert_eq!(dot.style.color, Some(crate::look::MUTE));
            }
        }
        let lang = bare("en");
        let mut warn = ban(Some(30 * DAY));
        warn.kind = Kind::Warn;
        let t = warned(&look, &lang, &cfg, &warn, 2, 0);
        assert!(t.plain().ends_with("■■■ 2 of 3"), "{}", t.plain());
        let full = t.lines[0].segments.iter().find(|s| s.text == "■■").unwrap();
        assert_eq!(full.style.color, Some(WARN));
        assert_eq!(
            unmuted(&look, &lang).lines[0].segments.iter().find(|s| s.text == "• ").unwrap().style.color,
            Some(LIFT)
        );
        let screen = ban_screen(&lang, &cfg, &ban(Some(7 * DAY)), DAY);
        assert_eq!(screen.lines[0].segments[0].style.color, Some(crate::look::BAN));
        let reason = screen.lines.iter().find(|l| l.plain().starts_with("Reason")).unwrap();
        assert_eq!(reason.segments[0].style.color, Some(look.ui.palette.labels));
    }

    /// A message file with the texts of an older version still formats: the
    /// code gives every placeholder those texts used.
    #[test]
    fn older_texts_still_format() {
        const OLD: &str = "notify-punish: \"{silent}&c&o{operator}&r {action} &c&o{target}&r{length}: &e&o{reason}&r ({kind} #{id})\"\n\
            reply-punish: \"Punished &c&o{target}&r{length} ({kind} #{id})\"\n\
            notify-revoke: \"{silent}&c&o{operator}&r lifted a punishment of &c&o{target}&r ({kind} #{id})\"\n\
            notify-escalation: \"{silent}Warning limit ({count}) reached by &c&o{target}&r: {kind}{length} (#{id})\"\n\
            player-muted: \"You are muted until &a&o{expires}&r ({remaining} left). Reason: &e&o{reason}&r (#{id})\"\n\
            player-mute-notice: \"&c&o{operator}&r muted you{length}. Reason: &e&o{reason}&r (#{id})\"\n\
            player-warned: \"&c&o{operator}&r warned you. Reason: &e&o{reason}&r (#{id}, active warnings: {count})\"\n";
        let (lang, w) = Lang::load(&[COMMON, LANG, PREFIX], "en", Some(OLD));
        assert!(w.is_empty(), "{w:?}");
        let (look, cfg, p) = (Look::default(), BansCfg::default(), ban(Some(DAY)));
        let mut texts = vec![
            notify_punish(&look, &lang, &cfg, &p, 0),
            punished(&look, &lang, &cfg, &p, 0),
            notify_revoke(&look, &lang, &cfg, &p, &Actor::console(CONSOLE), true, 0),
            notify_escalation(&look, &lang, &cfg, &p, 3, 0),
        ];
        let mut mute = ban(Some(DAY));
        mute.kind = Kind::Mute;
        texts.push(muted(&look, &lang, &cfg, &mute, 0));
        texts.push(mute_notice(&look, &lang, &cfg, &mute, 0));
        texts.push(warned(&look, &lang, &cfg, &p, 2, 0));
        for t in texts {
            assert!(!t.plain().contains('{') && !t.plain().contains('}'), "{}", t.plain());
        }
    }

    #[test]
    fn locale_choice() {
        let mut langs = Langs::single(en());
        langs.per_player = true;
        langs.others.insert("pl".into(), pl());
        assert_eq!(langs.for_locale(Some("pl_pl")).get("kind-warn"), "ostrzeżenie");
        assert_eq!(langs.for_locale(Some("de_de")).get("kind-warn"), "warning");
        assert_eq!(langs.for_locale(None).get("kind-warn"), "warning");
        langs.per_player = false;
        assert_eq!(langs.for_locale(Some("pl_pl")).get("kind-warn"), "warning");
    }
}
