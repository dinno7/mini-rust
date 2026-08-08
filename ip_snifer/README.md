# IP Snifer

A concurrent TCP port scanner written in Rust for educational purposes. This project demonstrates multi-threaded network programming, channel-based communication, and custom command-line argument parsing without external dependencies.

## Overview

`ip_snifer` scans the full TCP port range (1-65535) of a target IP address. It distributes the workload across multiple threads based on available CPU cores and reports open ports to standard output as they are discovered.

The tool is designed to be configurable via CLI flags, allowing users to tune concurrency, connection timeouts, and inter-request delays to avoid overwhelming target systems or triggering rate limits.

## Features

- Full TCP port range scanning (1 through 65535)
- Automatic thread count detection via `available_parallelism`
- Configurable jitter (thread count), timeout, and delay
- Custom lightweight CLI parser with flag and positional argument support
- Channel-based result streaming from worker threads to main thread
- Graceful error propagation from worker threads using boxed trait objects
- Zero external crate dependencies

## Build Requirements

- Rust stable toolchain (edition 2021 or later)
- No additional system libraries required

## Building

```sh
cargo build --release
```

The binary will be placed at `target/release/ip_snifer`.

## Usage

```
ip_snifer <IP_ADDRESS> [OPTIONS]
```

### Positional Arguments

| Argument    | Description                          |
|-------------|--------------------------------------|
| IP_ADDRESS  | Target IPv4 or IPv6 address to scan  |

### Options

| Flag              | Short | Description                              | Default |
|-------------------|-------|------------------------------------------|---------|
| `--jitter`        | `-j`  | Number of worker threads                 | Auto    |
| `--timeout`       | `-t`  | Connection timeout in seconds            | 3       |
| `--delay`         | `-d`  | Delay between each connection attempt in seconds | 0.5     |

### Examples

Scan with default settings:

```sh
ip_snifer 192.168.1.1
```

Scan with 8 threads, 2-second timeout, and no delay:

```sh
ip_snifer 10.0.0.1 -j 8 -t 2 -d 0
```

Scan with explicit long-form flags:

```sh
ip_snifer 172.16.0.5 --jitter 4 --timeout 5 --delay 1
```

## Architecture

### Module Structure

- **main.rs** -- Entry point. Parses CLI arguments, constructs the `Sniffer`, configures it from flags, initiates the scan, and prints results.
- **sniffer.rs** -- Core scanning logic. The `Sniffer` struct holds configuration and spawns worker threads that attempt TCP connections across partitioned port ranges. Results are sent back via an `mpsc::Receiver`.
- **cli_parser.rs** -- Minimal CLI parser implementing `FromIterator<String>`. Supports `--key=value`, `--key value`, `-k value`, and positional arguments.

### Threading Model

The port space is divided evenly among worker threads. Each thread independently iterates its assigned port range, attempts a TCP connection with the configured timeout, and sends either the open port number or the encountered error through a shared channel. The main thread receives results sequentially and prints open ports immediately.

The sending end of the channel is dropped after all threads are spawned, ensuring the receiver terminates cleanly once all workers complete.

### Port Partitioning

For N threads and P total ports:
- Each thread receives `P / N` ports
- Thread i scans from `(i * chunk) + 1` to `(i * chunk) + chunk`
- The last thread absorbs any remainder by extending to port 65535

## Output Format

Open ports are printed one per line:

```
✓ 22 is open
✓ 80 is open
✓ 443 is open
```

Closed or filtered ports produce no output. Errors from individual connection attempts are silently discarded in the current implementation.

## Educational Notes

This project intentionally avoids third-party crates to expose fundamental Rust concepts:

- Ownership transfer into spawned threads via `move` closures
- Channel-based producer-consumer patterns with `std::sync::mpsc`
- Lifetime and trait object usage (`Box<dyn Error + Send + Sync>`)
- Manual string parsing and iterator consumption
- Duration arithmetic and sleep-based throttling
- Builder-style mutation methods on structs

## License

This project is provided for educational use only. Always obtain proper authorization before scanning any network or host you do not own.
