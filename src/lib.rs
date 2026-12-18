pub mod app;
pub mod discord;
pub mod error;
pub mod http;
pub mod integrations;
pub mod jobs;
pub mod persistence;
pub mod shared;

pub mod test_helpers;

#[cfg(test)]
mod command_tree_tests {
    use poise::Command;
    use std::collections::HashSet;

    fn count_nodes(commands: &[Command<crate::app::Data, crate::error::BotError>]) -> usize {
        commands
            .iter()
            .map(|command| 1 + count_nodes(&command.subcommands))
            .sum()
    }

    #[test]
    fn command_tree_matches_parity_hierarchy() {
        let tree = crate::discord::commands::command_tree();
        assert_eq!(
            tree.len(),
            81,
            "77 individual commands + spotify/staff groups + honeypot/logging groups"
        );
        assert_eq!(
            count_nodes(&tree),
            129,
            "104 previous nodes + 12 honeypot nodes + 7 logging nodes + 6 new fun commands"
        );

        let names: HashSet<&str> = tree.iter().map(|c| c.name.as_ref()).collect();
        assert_eq!(names.len(), tree.len(), "top-level names must be unique");
        let expected: HashSet<&str> = [
            "help",
            "privacidad",
            "ping",
            "avatar",
            "banner",
            "userinfo",
            "serverinfo",
            "botinfo",
            "afk",
            "channel_config",
            "dado",
            "8ball",
            "moneda",
            "elegir",
            "porcentaje",
            "ship",
            "tictactoe",
            "rps",
            "rps_reto",
            "adivina",
            "adivina_chat",
            "ahorcado",
            "ahorcado_chat",
            "palabra",
            "palabra_chat",
            "verdad_reto",
            "trivia",
            "uno",
            "meme",
            "bloquear",
            "desbloquear",
            "bloqueados",
            "hug",
            "kiss",
            "pat",
            "slap",
            "poke",
            "cuddle",
            "highfive",
            "tickle",
            "bite",
            "punch",
            "lick",
            "dance",
            "handhold",
            "wink",
            "smug",
            "laugh",
            "smile",
            "happy",
            "cry",
            "blush",
            "wave",
            "celebrate",
            "thumbsup",
            "confused",
            "stare",
            "carino",
            "angrystare",
            "casamiento",
            "pareja",
            "divorcio",
            "recuperar",
            "test_setstreak",
            "test_setkisses",
            "test_forceunlock",
            "test_forcemarry",
            "test_forcedivorce",
            "test_resetrecovery",
            "clear",
            "timeout",
            "untimeout",
            "adwarn",
            "ig",
            "perfil",
            "frase",
            "sp",
            "staff",
            "spotify",
            "honeypot",
            "logging",
        ]
        .into_iter()
        .collect();
        assert_eq!(
            names, expected,
            "top-level command inventory must match parity"
        );

        fn assert_callbacks(commands: &[Command<crate::app::Data, crate::error::BotError>]) {
            for command in commands {
                assert!(
                    command.prefix_action.is_some() || command.slash_action.is_some(),
                    "{} has no prefix or slash callback",
                    command.qualified_name
                );
                assert_callbacks(&command.subcommands);
            }
        }
        assert_callbacks(&tree);

        let spotify = tree
            .iter()
            .find(|c| c.name == "spotify")
            .expect("spotify group");
        assert_eq!(
            spotify.subcommands.len(),
            16,
            "15 Spotify leaves + whitelist group"
        );

        let whitelist = spotify
            .subcommands
            .iter()
            .find(|c| c.name == "whitelist")
            .expect("spotify whitelist group");
        let whitelist_names: HashSet<&str> = whitelist
            .subcommands
            .iter()
            .map(|c| c.name.as_ref())
            .collect();
        assert_eq!(whitelist_names, HashSet::from(["add", "remove", "list"]));

        let spotify_names: HashSet<&str> = spotify
            .subcommands
            .iter()
            .map(|c| c.name.as_ref())
            .collect();
        assert_eq!(
            spotify_names,
            HashSet::from([
                "conectar",
                "completar",
                "status",
                "desconectar",
                "play",
                "pause",
                "resume",
                "siguiente",
                "prev",
                "volume",
                "search",
                "queue",
                "playlist",
                "shuffle",
                "repeat",
                "whitelist",
            ])
        );

        let staff = tree
            .iter()
            .find(|c| c.name == "staff")
            .expect("staff group");
        let honeypot = tree
            .iter()
            .find(|c| c.name == "honeypot")
            .expect("honeypot group");
        assert_eq!(
            honeypot.subcommands.len(),
            7,
            "create, edit, list, info, delete, delete_all, appeal"
        );
        let edit_group = honeypot
            .subcommands
            .iter()
            .find(|c| c.name == "edit")
            .expect("honeypot edit group");
        let edit_names: HashSet<&str> = edit_group
            .subcommands
            .iter()
            .map(|c| c.name.as_ref())
            .collect();
        assert_eq!(
            edit_names,
            HashSet::from(["ban", "softban", "timeout", "role"])
        );

        let logging = tree
            .iter()
            .find(|c| c.name == "logging")
            .expect("logging group");
        assert_eq!(logging.subcommands.len(), 2, "set and remove groups");
        let set_group = logging
            .subcommands
            .iter()
            .find(|c| c.name == "set")
            .expect("logging set group");
        let set_names: HashSet<&str> = set_group
            .subcommands
            .iter()
            .map(|c| c.name.as_ref())
            .collect();
        assert_eq!(set_names, HashSet::from(["channel", "role"]));
        let remove_group = logging
            .subcommands
            .iter()
            .find(|c| c.name == "remove")
            .expect("logging remove group");
        let remove_names: HashSet<&str> = remove_group
            .subcommands
            .iter()
            .map(|c| c.name.as_ref())
            .collect();
        assert_eq!(remove_names, HashSet::from(["channel", "role"]));

        assert_eq!(staff.subcommands.len(), 12, "12 staff subcommands");
        let staff_names: HashSet<&str> =
            staff.subcommands.iter().map(|c| c.name.as_ref()).collect();
        assert_eq!(
            staff_names,
            HashSet::from([
                "metrics",
                "leaderboard",
                "pending",
                "reports",
                "summary",
                "clear_stats",
                "config_roles",
                "config_channel",
                "config_coordinadores",
                "config_logs",
                "config_moderation",
                "config_tickets",
            ])
        );

        let sp = tree.iter().find(|c| c.name == "sp").expect("sp command");
        assert!(sp.aliases.is_empty());

        let ping = tree
            .iter()
            .find(|c| c.name == "ping")
            .expect("ping command");
        assert!(ping.aliases.is_empty(), "Python ping has no alias");
        let aliases = |name: &str| {
            tree.iter()
                .find(|command| command.name == name)
                .expect("expected command")
                .aliases
                .iter()
                .map(|alias| alias.as_ref())
                .collect::<HashSet<_>>()
        };
        assert_eq!(aliases("avatar"), HashSet::from(["av"]));
        assert_eq!(aliases("8ball"), HashSet::from(["bola8", "magic8"]));
        assert_eq!(aliases("spotify"), HashSet::from(["s"]));

        let test_commands = [
            "test_setstreak",
            "test_setkisses",
            "test_forceunlock",
            "test_forcemarry",
            "test_forcedivorce",
            "test_resetrecovery",
        ];
        for name in test_commands {
            let command = tree.iter().find(|c| c.name == name).expect("test command");
            assert!(command.hide_in_help, "{name} should be hidden from help");
        }
    }
}
