use std::{
    net::{AddrParseError, IpAddr, TcpStream},
    num::NonZero,
    str::FromStr,
    sync::mpsc::{self, Receiver},
    thread, time,
};

const MAX_PORT_NUM: u16 = 65535;
#[derive(Debug)]
pub struct Sniffer {
    ip: IpAddr,
    threads_count: usize,
    timeout: time::Duration,
    delay: time::Duration,
}

impl Sniffer {
    pub fn new(ip: IpAddr) -> Self {
        let threads_count = std::thread::available_parallelism()
            .unwrap_or(NonZero::new(1).unwrap())
            .get();
        Self {
            ip,
            threads_count,
            timeout: time::Duration::from_secs(3),
            delay: time::Duration::from_millis(500),
        }
    }
}

impl Sniffer {
    // Get IP
    pub fn ip(&mut self) -> IpAddr {
        self.ip
    }

    // Set thread count
    pub fn set_threads_count(&mut self, v: usize) {
        self.threads_count = v;
    }

    // Get thread count
    pub fn threads_count(&mut self) -> usize {
        self.threads_count
    }

    // Set timeout
    pub fn set_timeout(&mut self, v: time::Duration) {
        self.timeout = v;
    }

    // Set timeout
    pub fn set_delay(&mut self, v: time::Duration) {
        self.delay = v;
    }

    pub fn snif(&self) -> Receiver<Result<u16, Box<dyn std::error::Error + Send + Sync>>> {
        let (tx, rx) = mpsc::channel::<Result<u16, Box<dyn std::error::Error + Send + Sync>>>();
        let count_each_thread = MAX_PORT_NUM as usize / self.threads_count;
        let mut handlers = vec![];
        for i in 0..self.threads_count {
            let ip = self.ip;
            let timeout = self.timeout;
            let delay = self.delay;

            // INFO: Example
            // Total -> 100
            // Thread Count -> 4
            // Each -> 100 / 4 = 25
            // FROM -> i * EACH + 1
            // TO   -> FROM + EACH - 1
            // th 0 -> from: 1,  to: 25  -> from: 0 * 25 + 1, to: 1 + 25 - 1
            // th 1 -> from: 26, to: 50  -> from: 1 * 25 + 1, to: 26 + 25 - 1
            // th 2 -> from: 51, to: 75  -> from: 2 * 25 + 1, to: 51 + 25 - 1
            // th 3 -> from: 76, to: 100 -> from: 3 * 25 + 1, to: 76 + 25 - 1

            let from_port = ((i * count_each_thread) + 1) as u16;
            let to_port = {
                if i == self.threads_count - 1 {
                    MAX_PORT_NUM
                } else {
                    (from_port as usize + count_each_thread - 1) as u16
                }
            };

            let tx = tx.clone();
            let handler = std::thread::spawn(move || {
                for port in from_port..=to_port {
                    let addr = format!("{ip}:{port}");
                    match TcpStream::connect_timeout(&addr.parse().unwrap(), timeout) {
                        Ok(_) => {
                            let _ = tx.send(Ok(port));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(Box::new(e)));
                        }
                    };
                    if !delay.is_zero() {
                        thread::sleep(delay);
                    }
                }
            });
            handlers.push(handler);
        }

        drop(tx);
        rx
    }
}

impl FromStr for Sniffer {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ip = IpAddr::from_str(s)?;
        Ok(Self::new(ip))
    }
}
