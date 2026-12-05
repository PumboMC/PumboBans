//! Host-independent parts of the Pumpkin layer: names, the config template,
//! the layer's messages, and how permission nodes look on Pumpkin.

use std::collections::HashMap;

use pumbo_bans_core::BansCfg;
use pumbo_bans_core::render::Langs;
use pumbo_common::config::{self, Warning};
use pumbo_common::lang::{Bundle, COMMON, Lang};

/// Name of the plugin in Pumpkin: namespace of its permissions
/// (`pumbobans:ban`), its data folder (`plugins/data/pumbobans`) and the
/// recipient name other plugins send messages to.
pub const PLUGIN_NAME: &str = "pumbobans";

/// The server this build is for, shown in the load line and `/pumbobans version`.
/// The `mc263` build is for Pumpkin 0.2.1; build.sh sets `PUMBO_PUMPKIN=0.2.0`
/// for the file that loads on Pumpkin 0.2.0.
#[cfg(feature = "mc263")]
pub fn api_label() -> String {
    format!("Pumpkin {} / MC 26.3", option_env!("PUMBO_PUMPKIN").unwrap_or("0.2.1"))
}
#[cfg(feature = "mc262")]
pub fn api_label() -> String {
    "Pumpkin 0.1.0-dev / MC 26.2".into()
}
#[cfg(feature = "mcgit")]
pub fn api_label() -> String {
    "Pumpkin source build with the Pumbo hooks (pumbo/all) / MC 26.3".into()
}

/// Whether the commands may complete on Tab on `pumpkin`, the release that
/// Pumpkin reports (`0.2.1+26.3-26.51`). Pumpkin 0.2.2 asks a plugin for
/// suggestions on a thread without its async runtime and crashes, so from 0.2.2
/// on, and on a release this cannot read, the commands have no suggestions
/// until a release that asks safely is known.
pub fn host_suggests(pumpkin: &str) -> bool {
    let release = pumpkin.split(['+', '-']).next().unwrap_or_default();
    let mut parts = release.split('.').map(str::parse::<u32>);
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) => (major, minor, patch) < (0, 2, 2),
        _ => false,
    }
}

/// Commented `config.yml` written on first start.
pub const CONFIG_TEMPLATE: &str = include_str!("../assets/config.yml");

/// Messages of the Pumpkin layer (prefix and platform notes).
pub const LANG: Bundle = Bundle {
    name: "bans-pumpkin",
    files: &[("en", include_str!("../lang/en.yml")), ("pl", include_str!("../lang/pl.yml"))],
};

/// Every message bundle, in load order.
pub const BUNDLES: [Bundle; 3] = [COMMON, pumbo_bans_core::LANG, LANG];

/// The short commands to register next to `/pumbobans`: Pumpkin's own
/// commands and those of the other Pumbo plugins are skipped with a warning.
pub fn aliases(cfg: &pumbo_bans_core::BansCfg) -> (Vec<String>, Vec<pumbo_common::config::Warning>) {
    cfg.commands.names.aliases_to_register(PLUGIN_NAME, |name| {
        let node = format!("minecraft:command.{name}");
        let builtin = pumbo_common::pumpkin::COMMAND_NODES.contains(&node.as_str())
            || pumbo_common::pumpkin::UNGUARDED_ALIASES.iter().any(|(alias, ..)| *alias == name);
        let owner = if builtin { Some("Pumpkin") } else { pumbo_common::pumpkin::pumbo_command_owner(name) };
        owner.filter(|o| *o != "PumboBans").map(str::to_string)
    })
}

/// The chat look on Pumpkin: the colours and short commands of the config,
/// permissions as Pumpkin writes them.
pub fn look(cfg: &pumbo_bans_core::BansCfg) -> pumbo_bans_core::look::Look {
    pumbo_bans_core::look::Look { node: pumpkin_node, ..pumbo_bans_core::look::Look::of(cfg, &aliases(cfg).0) }
}

/// Pumpkin only accepts permission nodes in the plugin's namespace, so the
/// shared node `pumbo.bans.<action>` is registered as `pumbobans:<action>`.
pub fn pumpkin_node(node: &str) -> String {
    let prefix = format!("pumbo.{}.", pumbo_bans_core::ID);
    let action = node.strip_prefix(&prefix).unwrap_or(node);
    format!("{PLUGIN_NAME}:{action}")
}

/// Who gets a node without being given it: an operator level, or nobody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Default {
    Op(u8),
    Nobody,
}

/// Default and description of a node (`pumbo.bans.<action>`).
pub fn node_info(node: &str) -> (Default, String) {
    let prefix = format!("pumbo.{}.", pumbo_bans_core::ID);
    let action = node.strip_prefix(&prefix).unwrap_or(node);
    let (default, what) = match action {
        a if a.starts_with("admin.") => {
            (Default::Op(4), format!("PumboBans administration: {}", a.trim_start_matches("admin.")))
        }
        "viewips" => (Default::Op(4), "See full IP addresses in /alts".into()),
        "exempt.bypass" => (Default::Op(4), "Punish players who are exempt".into()),
        a if a.starts_with("exempt.") => {
            (Default::Nobody, format!("Cannot be punished with {}", a.trim_start_matches("exempt.")))
        }
        a if a.starts_with("limit.") => {
            (Default::Nobody, format!("Length limits of group {}", a.trim_start_matches("limit.")))
        }
        "notify" => (Default::Op(3), "See punishments placed by staff".into()),
        "notify.silent" => (Default::Op(3), "See silent punishments too".into()),
        "notify.alts" => (Default::Op(3), "See when someone joins from a banned account's address".into()),
        a => (Default::Op(3), format!("Use /pumbobans {a}")),
    };
    (default, what)
}

/// Reads the language files (writing the bundled ones on first start): the
/// configured default plus every other language with a file or bundled text.
pub fn load_langs(dir: &str, cfg: &BansCfg) -> (Langs, Vec<Warning>) {
    let mut warnings = Vec::new();
    let lang_dir = format!("{dir}/lang");
    let mut codes: Vec<String> = Lang::builtin_codes(&BUNDLES).iter().map(|c| (*c).to_string()).collect();
    if let Ok(entries) = std::fs::read_dir(&lang_dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(code) = name.strip_suffix(".yml") {
                codes.push(code.to_string());
            }
        }
    }
    if !codes.contains(&cfg.language) {
        codes.push(cfg.language.clone());
    }
    codes.sort();
    codes.dedup();
    let mut all = HashMap::new();
    for code in &codes {
        let path = format!("{lang_dir}/{code}.yml");
        let (text, w) = config::read_or_create(&path, &Lang::template(&BUNDLES, code));
        warnings.extend(w);
        let (lang, w) = Lang::load(&BUNDLES, code, Some(&text));
        warnings.extend(w.into_iter().map(|w| Warning { message: format!("lang/{code}.yml: {}", w.message), ..w }));
        all.insert(code.clone(), lang);
    }
    let default = all.remove(&cfg.language).unwrap_or_else(|| Lang::load(&BUNDLES, "en", None).0);
    (Langs { default, others: all, per_player: cfg.per_player_language }, warnings)
}

/// Reads `config.yml`, writing the template on first start.
pub fn load_config(dir: &str) -> (BansCfg, Vec<Warning>) {
    let (text, w) = config::read_or_create(&format!("{dir}/config.yml"), CONFIG_TEMPLATE);
    let (cfg, mut warnings) = config::load::<BansCfg>(&text);
    warnings.extend(w);
    warnings.extend(config::old_files(dir));
    (cfg, warnings)
}

#[cfg(test)]
mod tests {
    use pumbo_common::lang::check_bundle;

    use super::*;

    #[test]
    fn short_commands_and_colours_from_the_config() {
        assert_eq!(aliases(&BansCfg::default()).0, ["pb"]);
        let (cfg, w) = config::load::<BansCfg>("commands:\n  aliases: [bans, tp, pa]\ncolors:\n  dark: \"#123456\"\n");
        assert!(w.is_empty(), "{w:?}");
        let (list, warnings) = aliases(&cfg);
        // /tp is Pumpkin's, /pa is PumboAuth's
        assert_eq!(list, ["bans"]);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        let look = look(&cfg);
        assert_eq!(look.root, "/bans");
        assert_eq!(look.ui.palette.dark, pumbo_common::text::Color::Rgb(0x123456));
        assert_eq!((look.node)("pumbo.bans.ban"), "pumbobans:ban");
        assert_eq!(super::look(&config::load::<BansCfg>("commands:\n  aliases: []\n").0).root, "/pumbobans");
    }

    #[test]
    fn template_is_the_default() {
        let (cfg, w) = config::load::<BansCfg>(CONFIG_TEMPLATE);
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(cfg, BansCfg::default());
    }

    #[test]
    fn messages() {
        assert_eq!(check_bundle(&LANG), Vec::<String>::new());
        let (en, w) = Lang::load(&BUNDLES, "en", None);
        assert!(w.is_empty(), "{w:?}");
        // messages to players start with a dot, replies with [PB]
        assert_eq!(en.get("prefix"), "");
        let reply = pumbo_common::style::error(&en, "error-db", &pumbo_common::text::Args::new());
        assert!(reply.plain().starts_with("The punishment database"), "{}", reply.plain());
    }

    #[cfg(feature = "mc263")]
    #[test]
    fn label() {
        if option_env!("PUMBO_PUMPKIN").is_none() {
            assert_eq!(api_label(), "Pumpkin 0.2.1 / MC 26.3");
        }
    }

    #[test]
    fn tab_completion_only_on_releases_before_pumpkin_0_2_2() {
        for on in ["0.2.1+26.3-26.51", "0.2.0+26.3-26.51", "0.1.0-dev+26.2-26.45", "0.2.1"] {
            assert!(host_suggests(on), "{on}");
        }
        for off in ["0.2.2+26.3-26.60", "0.2.2", "0.2.10", "0.3.0", "1.0.0", "", "0.2", "0.2.1.1", "x.y.z"] {
            assert!(!host_suggests(off), "{off}");
        }
    }

    #[test]
    fn nodes() {
        assert_eq!(pumpkin_node("pumbo.bans.ban"), "pumbobans:ban");
        assert_eq!(pumpkin_node("pumbo.bans.exempt.ban"), "pumbobans:exempt.ban");
        assert_eq!(node_info("pumbo.bans.exempt.ban").0, Default::Nobody);
        assert_eq!(node_info("pumbo.bans.admin.reload").0, Default::Op(4));
        assert_eq!(node_info("pumbo.bans.ban").0, Default::Op(3));
    }

    #[test]
    fn files_are_written_and_read() {
        let dir = std::env::temp_dir().join(format!("pumbobans-setup-{}", std::process::id()));
        let dir = dir.to_string_lossy().to_string();
        let (cfg, w) = load_config(&dir);
        assert!(w.is_empty(), "{w:?}");
        assert!(std::path::Path::new(&format!("{dir}/config.yml")).exists());
        let mut cfg = cfg;
        cfg.language = "pl".into();
        let (langs, w) = load_langs(&dir, &cfg);
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(langs.default.get("kind-warn"), "ostrzeżenie");
        assert!(langs.others.contains_key("en"));
        let _ = std::fs::remove_file(format!("{dir}/config.yml"));
        let _ = std::fs::remove_file(format!("{dir}/lang/en.yml"));
        let _ = std::fs::remove_file(format!("{dir}/lang/pl.yml"));
        let _ = std::fs::remove_dir(format!("{dir}/lang"));
        let _ = std::fs::remove_dir(&dir);
    }
}
