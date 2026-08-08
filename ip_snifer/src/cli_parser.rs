use std::{collections::HashMap, iter::FromIterator};

#[derive(Debug)]
pub struct CliCommand {
    pub cmd: String,
    pub flags: HashMap<String, String>,
    pub value: String,
}

impl FromIterator<String> for CliCommand {
    fn from_iter<I: IntoIterator<Item = String>>(iter: I) -> Self {
        let mut args = iter.into_iter();
        let mut cli_command = Self {
            cmd: String::new(),
            flags: HashMap::new(),
            value: String::new(),
        };

        cli_command.cmd = args.next().unwrap_or_default();

        // INFO: Parse flags
        while let Some(cursor) = args.next() {
            if cursor.starts_with("--") || cursor.starts_with("-") {
                let mut flag_key;
                let flag_value;

                if cursor.split("=").count() == 2 {
                    let mut splitted = cursor.split("=");
                    flag_key = splitted.next().unwrap().to_string();
                    flag_value = splitted.next().unwrap().to_string();
                } else {
                    flag_key = cursor;
                    flag_value = args.next().unwrap_or(String::from("true"));
                }
                if !flag_key.is_empty() {
                    flag_key = flag_key.trim_start_matches("-").to_string();
                    cli_command.flags.insert(flag_key, flag_value);
                }
            } else {
                cli_command.value = cursor;
            }
        }
        cli_command
    }
}
