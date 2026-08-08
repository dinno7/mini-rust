mod cli_parser;
mod sniffer;

use std::{env, iter::FromIterator, str::FromStr, time};

use crate::{cli_parser::CliCommand, sniffer::Sniffer};

// ip_sniffer 192.168.200.12
// ip_sniffer 192.168.200.12 -t 1 -d 1 -j 100
//
// -j, --jitter -> thread count
// -t, --timeout -> timeout for each request (default 3s)
// -d, --delay -> delay between each request (default 500ms)

fn main() {
    let envs = env::args();
    let cli_command = CliCommand::from_iter(envs);
    let mut sniffer = Sniffer::from_str(&cli_command.value)
        .expect("Failed to parse ip, please provide valid one");
    if let Some(jitter_value) = cli_command
        .flags
        .get("jitter")
        .or(cli_command.flags.get("j"))
    {
        let jitter_value = jitter_value.parse::<usize>();
        if let Ok(jitter) = jitter_value {
            sniffer.set_threads_count(jitter);
        }
    }

    if let Some(timeout_secs) = cli_command
        .flags
        .get("timeout")
        .or(cli_command.flags.get("t"))
    {
        let timeout_secs = timeout_secs.parse::<u64>();
        if let Ok(timeout) = timeout_secs {
            sniffer.set_timeout(time::Duration::from_secs(timeout));
        }
    }

    if let Some(delay_secs) = cli_command
        .flags
        .get("delay")
        .or(cli_command.flags.get("d"))
    {
        let delay_secs = delay_secs.parse::<u64>();
        if let Ok(delay) = delay_secs {
            sniffer.set_delay(time::Duration::from_secs(delay));
        }
    }

    println!(
        "Scanning {} ports with {} threads...",
        sniffer.ip(),
        sniffer.threads_count(),
    );

    let rx = sniffer.snif();

    while let Ok(res) = rx.recv() {
        if let Ok(port) = res {
            println!("✓ {port} is open ")
        }
    }
}
