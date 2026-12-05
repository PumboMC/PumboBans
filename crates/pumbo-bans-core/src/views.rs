//! Panels of PumboBans: lists of punishments as tables (history, active bans
//! and mutes, warnings, accounts on one address), one punishment as a card and
//! the check of a player.

use std::time::Duration;

use pumbo_common::lang::Lang;
use pumbo_common::rich::{Click, Line, Segment, Text};
use pumbo_common::style;
use pumbo_common::text::{Args, Color, Style};
use pumbo_common::time::format_duration_coarse;
use pumbo_common::ui::{self, column};

use crate::engine::Alt;
use crate::look::{Look, NONE};
use crate::model::Punishment;
use crate::render::{actor_name, plain_kind, reason_raw};

/// Where the columns of a list of punishments start, after the tag: number,
/// kind or name, reason, state.
const ID: u32 = 17;
const KIND: u32 = 41;
const NAME_REASON: u32 = 132;
const REASON: u32 = 88;
const STATE: u32 = 222;

/// `6d 23h`, `13d`, `2h`.
fn short(ms: u64) -> String {
    format_duration_coarse(Duration::from_millis(ms), 2)
}

/// The state of a punishment at `now`: `6d 23h left`, `permanent`, `ended`,
/// `lifted by Admin`, `3d ago` (kicks).
pub fn state(lang: &Lang, p: &Punishment, now: u64) -> String {
    if let Some(r) = &p.revoked {
        return lang.format("state-lifted", &Args::new().arg(actor_name(lang, &r.by)));
    }
    if !p.kind.is_lasting() {
        return lang.format("state-ago", &Args::new().arg(short(now.saturating_sub(p.created))));
    }
    if !p.is_active(now) {
        return lang.get("state-ended");
    }
    match p.remaining(now) {
        Some(ms) => lang.format("state-left", &Args::new().arg(short(ms))),
        None => lang.get("state-permanent"),
    }
}

/// The title of a list in the light colour, values white.
fn title(look: &Look, lang: &Lang, key: &str, args: &Args) -> Line {
    let text = Text::parse_with(&lang.format(key, args), Style::colored(look.ui.palette.light));
    text.lines.into_iter().next().unwrap_or_default()
}

/// A page of `rows` (`page` from 1) under `title`, the pages in the bottom bar
/// running `command <page>`; an empty list has one `none` row.
fn paged(look: &Look, lang: &Lang, title: Line, rows: Vec<Line>, size: usize, page: usize, command: &str) -> Text {
    let ui = &look.ui;
    if rows.is_empty() {
        return ui.panel(title, vec![ui.none(2, &lang.get("view-none"))], Line::new());
    }
    let size = size.max(1);
    let pages = rows.len().div_ceil(size);
    let page = page.clamp(1, pages);
    let shown = rows.into_iter().skip((page - 1) * size).take(size).collect();
    let foot = if pages > 1 { ui.pages(page, pages, command) } else { Line::new() };
    ui.panel(title, shown, foot)
}

/// A row of a list of punishments: the strip, the number, the kind (or the
/// player), the reason and the state; a lasting punishment in force has a white
/// reason and its state in its colour, everything else is grey. A click shows
/// the punishment.
fn row(look: &Look, lang: &Lang, p: &Punishment, now: u64, by_name: bool) -> Vec<Line> {
    let color = look.color(p.kind);
    let live = p.revoked.is_none() && p.kind.is_lasting() && p.is_active(now);
    let grey = |live_color: Color| if live { live_color } else { style::INFO };
    let second = if by_name {
        Segment::colored(p.victim_name.clone().unwrap_or_else(|| p.target_label()), style::VALUE)
    } else {
        Segment::colored(plain_kind(lang, p.kind), color)
    };
    let reason_color = if by_name { style::INFO } else { grey(style::VALUE) };
    let state_color = if by_name { style::VALUE } else { grey(color) };
    let room = if by_name { STATE - NAME_REASON - 4 } else { STATE - REASON - 4 };
    vec![
        look.ui.item(2, ui::strip(color), Line::new()),
        Line::from(Segment::colored(format!("#{}", p.id), style::VALUE)),
        Line::from(second).truncate(if by_name { NAME_REASON - KIND - 4 } else { REASON - KIND - 4 }),
        Line::from(Segment::colored(reason_raw(lang, p), reason_color)).truncate(room),
        Line::from(Segment::colored(state(lang, p, now), state_color)),
    ]
}

/// A table of punishments (`by_name`: the player instead of the kind, as in
/// the lists of active bans and mutes).
fn table(look: &Look, lang: &Lang, list: &[Punishment], now: u64, by_name: bool) -> Vec<Line> {
    let columns = if by_name {
        [column(ID, 0), column(KIND, 4), column(NAME_REASON, 4), column(STATE, 4)]
    } else {
        [column(ID, 0), column(KIND, 4), column(REASON, 4), column(STATE, 4)]
    };
    let rows = list.iter().map(|p| row(look, lang, p, now, by_name)).collect();
    let hover = Text::parse_with(&lang.get("view-click-show"), Style::colored(style::INFO));
    look.ui
        .table(&columns, None, rows)
        .into_iter()
        .zip(list)
        .map(|(line, p)| line.on_click(Click::Run(format!("{} info #{}", look.root, p.id))).on_hover(hover.clone()))
        .collect()
}

/// What a list shows: its title message, whose list it is, the page command.
pub struct List<'a> {
    pub title: &'a str,
    pub target: &'a str,
    pub command: String,
    /// The player in the second column instead of the kind.
    pub by_name: bool,
}

/// A list of punishments as a table panel.
#[allow(clippy::too_many_arguments)]
pub fn list_view(
    look: &Look,
    lang: &Lang,
    list: &[Punishment],
    what: &List<'_>,
    size: usize,
    page: usize,
    now: u64,
) -> Text {
    let count = style::value(style::number(lang, list.len() as u64));
    let pages = list.len().div_ceil(size.max(1)).max(1);
    let args = Args::new()
        .with("target", style::value(what.target))
        .with("count", count)
        .with("page", page.clamp(1, pages))
        .with("pages", pages);
    let rows = table(look, lang, list, now, what.by_name);
    paged(look, lang, title(look, lang, what.title, &args), rows, size, page, &what.command)
}

/// The accounts that shared an address with a player: the strip says which
/// one is punished; the address only for staff with `viewips`.
pub fn alts(look: &Look, lang: &Lang, of: &str, alts: &[Alt], view_ips: bool) -> Text {
    let args = Args::new().with("target", style::value(of)).with("count", style::value(alts.len()));
    let title = title(look, lang, "alts-header", &args);
    let rows: Vec<Vec<Line>> = alts
        .iter()
        .map(|a| {
            let (color, word) = if a.banned {
                (look.color(crate::model::Kind::Ban), lang.get("state-ban"))
            } else if a.muted {
                (look.color(crate::model::Kind::Mute), lang.get("state-mute"))
            } else {
                (NONE, String::new())
            };
            let address = if view_ips { a.address.to_string() } else { crate::commands::mask_ip(a.address) };
            vec![
                look.ui.item(2, ui::strip(color), Line::from(Segment::colored(a.name.clone(), style::VALUE))),
                Line::from(Segment::colored(address, style::INFO)),
                Line::from(Segment::colored(word, color)),
            ]
        })
        .collect();
    let hover = Text::parse_with(&lang.get("view-click-show"), Style::colored(style::INFO));
    let lines = look
        .ui
        .table(&[column(60, 4), column(150, 4)], None, rows)
        .into_iter()
        .zip(alts)
        .map(|(line, a)| {
            line.on_click(Click::Run(format!("{} {}", look.command("history"), a.name))).on_hover(hover.clone())
        })
        .collect();
    paged(look, lang, title, lines, usize::MAX, 1, "")
}

/// One punishment as a card: the title in its colour, the fields, and a meter
/// of the time left, full only while all of it is ahead and empty only after
/// its end (no meter for one without an end). The row of the player shows
/// their history; the row of the meter types the command that lifts it.
pub fn card(look: &Look, lang: &Lang, cfg: &crate::config::BansCfg, p: &Punishment, now: u64, view_ips: bool) -> Text {
    let ui = &look.ui;
    let color = look.color(p.kind);
    let value = |v: String| Line::from(Segment::colored(v, style::VALUE));
    let field = |key: &str, v: Line| ui.field(&lang.get(key), v);
    let title = Line::from(Segment::colored(lang.get(crate::render::card_key(p.kind)), color))
        .with(Segment::colored(format!(" #{}", p.id), style::VALUE));
    let who = match (&p.target, view_ips) {
        (crate::model::Target::Address { net }, false) => crate::commands::mask_ip(net.network()),
        _ => p.victim_name.clone().unwrap_or_else(|| p.target_label()),
    };
    let show = Text::parse_with(&lang.get("view-click-show"), Style::colored(style::INFO));
    let mut rows = vec![
        field("card-player", value(who.clone()))
            .on_click(Click::Run(format!("{} {who}", look.command("history"))))
            .on_hover(show),
        field("card-by", value(actor_name(lang, &p.operator))),
        field("card-reason", value(reason_raw(lang, p))),
        field(
            "card-given",
            value(crate::dates::format_date_zoned(p.created, cfg.notifications.timezone_offset_minutes)),
        ),
    ];
    if p.kind.is_lasting() {
        rows.push(field("card-until", value(crate::render::expires_text(lang, cfg, p))));
    }
    let scope = if p.scope == "*" { lang.get("scope-global") } else { p.scope.clone() };
    rows.push(field("card-server", value(scope)));
    if let Some(r) = &p.revoked {
        rows.push(field("card-state", value(lang.format("state-lifted", &Args::new().arg(actor_name(lang, &r.by))))));
    } else if let (true, Some(length)) = (p.kind.is_lasting(), p.length()) {
        let left = p.remaining(now).unwrap_or(0);
        let of = lang.format(
            "card-of",
            &Args::new().arg(style::value(short(left))).arg(style::value(crate::render::duration(lang, length))),
        );
        let meter = ui::meter(&[color], left, length, 10)
            .with(Segment::new(" ", Style::default()))
            .append(Line::parse_with(&of, Style::colored(style::INFO)));
        let lift = match p.kind {
            crate::model::Kind::Ban => "unban",
            crate::model::Kind::Mute => "unmute",
            _ => "unwarn",
        };
        let hover = Text::parse_with(&lang.get("card-click-lift"), Style::colored(style::INFO));
        let row = field("card-left", meter);
        rows.push(if left > 0 {
            row.on_click(Click::Suggest(format!("{} #{}", look.command(lift), p.id))).on_hover(hover)
        } else {
            row
        });
    } else if p.kind.is_lasting() {
        rows.push(field("card-left", value(lang.get("state-permanent"))));
    }
    ui.panel(title, rows, Line::new())
}

/// What a player has now, for `check`.
pub struct Check<'a> {
    pub name: &'a str,
    pub ban: Option<Punishment>,
    pub mute: Option<Punishment>,
    /// Active warnings; `None` for an address.
    pub warns: Option<usize>,
}

/// `check`: one panel with three rows in a fixed order (ban, mute,
/// warnings); a dark strip where there is nothing, the warnings as squares up
/// to the next step of `warnings.escalation` and what that step brings.
pub fn check(look: &Look, lang: &Lang, cfg: &crate::config::BansCfg, c: &Check<'_>, now: u64) -> Text {
    let ui = &look.ui;
    let label = |key: &str| Segment::colored(format!("{}: ", lang.get(key)), ui.palette.labels);
    let sep = || Segment::colored(" · ", style::MUTED);
    let show = Text::parse_with(&lang.get("view-click-show"), Style::colored(style::INFO));
    let none = || Segment::colored(lang.get("view-none"), NONE);
    let mut rows = Vec::new();
    for (key, found, kind) in
        [("check-label-ban", &c.ban, crate::model::Kind::Ban), ("check-label-mute", &c.mute, crate::model::Kind::Mute)]
    {
        let row = match found {
            Some(p) => {
                let color = look.color(kind);
                let line = Line::from(label(key))
                    .with(Segment::colored(reason_raw(lang, p), style::VALUE))
                    .with(sep())
                    .with(Segment::colored(state(lang, p, now), color))
                    .with(sep())
                    .with(Segment::colored(format!("#{}", p.id), style::INFO));
                ui.item(2, ui::strip(color), line)
                    .on_click(Click::Run(format!("{} info #{}", look.root, p.id)))
                    .on_hover(show.clone())
            }
            None => ui.item(2, ui::strip(NONE), Line::from(label(key)).with(none())),
        };
        rows.push(row);
    }
    let count = c.warns.unwrap_or(0);
    let color = if count > 0 { crate::look::WARN } else { NONE };
    let mut warns = Line::from(label("check-label-warns"));
    match (c.warns, crate::render::warn_squares(lang, cfg, count)) {
        (Some(_), Some(squares)) => {
            warns = warns.append(squares);
            if let Some(step) = crate::render::next_step(cfg, count) {
                let length = match crate::config::parse_length(&step.duration) {
                    Some(pumbo_common::time::Term::Limited(d)) => {
                        let ms = u64::try_from(d.as_millis()).unwrap_or(u64::MAX);
                        lang.format(
                            "length-for",
                            &Args::new().with("length", style::value(crate::render::duration(lang, ms))),
                        )
                    }
                    _ if step.action == "kick" => String::new(),
                    _ => lang.get("length-permanent"),
                };
                let what = crate::model::Kind::parse(&step.action)
                    .map_or_else(|| step.action.clone(), |k| plain_kind(lang, k));
                let then = lang.format("check-then", &Args::new().arg(format!("{what}{length}")));
                warns = warns.with(sep()).append(Line::parse_with(&then, Style::colored(style::INFO)));
            }
        }
        (Some(n), None) => warns = warns.with(Segment::colored(n.to_string(), style::VALUE)),
        (None, _) => warns = warns.with(none()),
    }
    let mut warns = ui.item(2, ui::strip(color), warns);
    if c.warns.is_some_and(|n| n > 0) {
        warns = warns.on_click(Click::Run(format!("{} {}", look.command("warns"), c.name))).on_hover(show);
    }
    rows.push(warns);
    let title = title(look, lang, "check-title", &Args::new().with("target", style::value(c.name)));
    ui.panel(title, rows, Line::new())
}

#[cfg(test)]
mod tests {
    use pumbo_common::id::Uuid;
    use pumbo_common::lang::COMMON;

    use super::*;
    use crate::model::{Actor, Kind, Revocation, Target};

    const DAY: u64 = 86_400_000;

    fn punishment(id: u64, kind: Kind, reason: &str, expires: Option<u64>) -> Punishment {
        Punishment {
            id,
            kind,
            target: Target::player(Uuid(1)),
            victim_name: Some("Steve".into()),
            victim_uuid: None,
            operator: Actor::player(Uuid(2), "Admin"),
            reason: reason.into(),
            created: 0,
            expires,
            silent: false,
            template: None,
            scope: "*".into(),
            revoked: None,
            source: None,
        }
    }

    /// Pixels before the first segment that contains `text`.
    fn x(line: &Line, text: &str) -> u32 {
        line.segments.iter().take_while(|s| !s.text.contains(text)).map(Segment::width).sum()
    }

    /// B6 of the chat UI mockups.
    #[test]
    fn a_punishment_as_a_card() {
        let (lang, _) = Lang::load(&[COMMON, crate::LANG], "en", None);
        let (look, cfg) = (Look::default(), crate::config::BansCfg::default());
        let p = punishment(42, Kind::Ban, "griefing", Some(7 * DAY));
        let squares = |t: &Text, c: Color| {
            let row = t.lines.iter().find(|l| l.plain().contains("Left:")).unwrap().clone();
            row.segments.iter().filter(|s| s.style.color == Some(c)).map(|s| s.text.matches('■').count()).sum::<usize>()
        };
        let card_at = |now: u64| card(&look, &lang, &cfg, &p, now, true);
        let fresh = card_at(0);
        assert_eq!(fresh.lines.len(), 9, "{}", fresh.plain());
        assert_eq!(
            fresh.lines[0].segments.iter().find(|s| s.text == "Ban").unwrap().style.color,
            Some(crate::look::BAN)
        );
        assert_eq!(squares(&fresh, crate::look::BAN), 10, "all of it ahead: full");
        assert_eq!(squares(&card_at(DAY), crate::look::BAN), 9);
        assert_eq!(squares(&card_at(7 * DAY - 1), crate::look::BAN), 1, "a moment left: not empty");
        assert_eq!(squares(&card_at(8 * DAY), crate::look::BAN), 0, "after its end: empty");
        let player = &fresh.lines[1];
        assert!(player.segments.iter().any(|s| s.click == Some(Click::Run("/history Steve".into()))));
        let left = fresh.lines.iter().find(|l| l.plain().contains("Left:")).unwrap();
        assert!(left.segments.iter().any(|s| s.click == Some(Click::Suggest("/unban #42".into()))));
        let forever = card(&look, &lang, &cfg, &punishment(43, Kind::Ban, "x", None), 0, true);
        assert!(!forever.plain().contains('■') && forever.plain().contains("Left: permanent"), "{}", forever.plain());
        let mut by_ip = punishment(44, Kind::Ban, "bots", Some(DAY));
        by_ip.target = Target::Address { net: pumbo_common::id::Cidr::parse("203.0.113.7").unwrap() };
        by_ip.victim_name = None;
        assert!(card(&look, &lang, &cfg, &by_ip, 0, false).plain().contains("Player: 203.0.x.x"));
    }

    /// B5 of the chat UI mockups.
    #[test]
    fn a_history_is_a_table() {
        let (lang, _) = Lang::load(&[COMMON, crate::LANG], "en", None);
        let look = Look::default();
        let mut lifted = punishment(37, Kind::Ban, "x-ray", None);
        lifted.revoked = Some(Revocation { by: Actor::player(Uuid(2), "Admin"), at: DAY, reason: None });
        let list = [
            punishment(142, Kind::Ban, "griefing", Some(7 * DAY)),
            punishment(40, Kind::Mute, "spam in chat and in every channel of the whole server", Some(DAY / 2)),
            lifted,
            punishment(7, Kind::Warn, "bad language", Some(30 * DAY)),
        ];
        let what = List { title: "history-header", target: "Steve", command: "/history Steve".into(), by_name: false };
        let text = list_view(&look, &lang, &list, &what, 3, 1, DAY);
        assert_eq!(text.lines.len(), 5, "{}", text.plain());
        assert!(text.lines[0].plain().contains("Punishments of Steve: 4"));
        let rows = &text.lines[1..4];
        assert!(rows.iter().all(|r| x(r, "#") == 26 + 17));
        let kinds: Vec<u32> = rows.iter().zip(["ban", "mute", "ban"]).map(|(r, k)| x(r, k)).collect();
        assert!(kinds.iter().all(|k| *k == kinds[0]), "{kinds:?}");
        let states: Vec<u32> = rows.iter().zip(["left", "ended", "lifted"]).map(|(r, k)| x(r, k)).collect();
        assert!(states.iter().all(|s| *s == 26 + 222), "{states:?}");
        // in force: white reason, state in the colour of the punishment; the rest grey
        let seg = |r: &Line, t: &str| r.segments.iter().find(|s| s.text.contains(t)).unwrap().style.color;
        assert_eq!(seg(&rows[0], "griefing"), Some(style::VALUE));
        assert_eq!(seg(&rows[0], "left"), Some(crate::look::BAN));
        assert_eq!(seg(&rows[1], "ended"), Some(style::INFO));
        assert!(rows[1].plain().contains("..."), "a long reason is cut: {}", rows[1].plain());
        assert!(rows.iter().all(|r| r.width() <= pumbo_common::rich::CHAT_WIDTH));
        assert!(rows[0].segments.iter().skip(4).all(|s| s.click == Some(Click::Run("/pb info #142".into()))));
        // the pages in the bottom bar
        let foot = text.lines.last().unwrap();
        assert!(foot.plain().contains("◀ 1/2 ▶"), "{}", foot.plain());
        assert_eq!(
            foot.segments.iter().find(|s| s.text == "▶").unwrap().click,
            Some(Click::Run("/history Steve 2".into()))
        );
    }
}
