//! One UI per user: a second launch (e.g. the Start Menu while autostart
//! already runs it in the tray) brings the running window forward instead of
//! adding a second tray icon and doubling every notification.
//!
//! The first UI listens on a loopback port. A later launch connects, names
//! its user, and exits if the running UI belongs to the same user. Anything
//! else (another Windows user's UI, an unrelated program on the port, no
//! answer) lets the new launch run normally, so the guard can only ever
//! prevent a duplicate, never block the UI.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

/// Loopback port of the running UI (the collector uses 47800).
pub const PORT: u16 = 47_801;
const TIMEOUT: Duration = Duration::from_secs(1);
const GREETING: &str = "UPS-BMC";
/// Longest line read from the other side.
const MAX_LINE: u64 = 256;

/// What a new launch asks the running UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// Show the window (a normal launch).
    Show,
    /// Only check that it runs (autostart with `--minimized`).
    Ping,
}

impl Request {
    fn word(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Ping => "ping",
        }
    }
}

/// The outcome of [`claim`].
#[derive(Debug)]
pub enum Instance {
    /// No UI of this user runs: this one is the first. Pass the listener to [`serve`].
    First(TcpListener),
    /// This user's UI is already running and was asked to show itself: exit.
    AlreadyRunning,
    /// The port is taken by something else: run without the guard.
    Unguarded,
}

fn user() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default()
}

fn address(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

/// Becomes the first instance, or hands `request` to the running one.
pub fn claim(request: Request) -> Instance {
    claim_on(PORT, request, &user())
}

fn claim_on(port: u16, request: Request, user: &str) -> Instance {
    match TcpListener::bind(address(port)) {
        Ok(listener) => Instance::First(listener),
        Err(_) if ask(port, request, user).unwrap_or(false) => Instance::AlreadyRunning,
        Err(_) => Instance::Unguarded,
    }
}

/// Sends `UPS-BMC <show|ping> <user>`; true when the running UI answers `ok`.
fn ask(port: u16, request: Request, user: &str) -> std::io::Result<bool> {
    let mut stream = TcpStream::connect_timeout(&address(port), TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    writeln!(stream, "{GREETING} {} {user}", request.word())?;
    let mut reply = String::new();
    BufReader::new(stream)
        .take(MAX_LINE)
        .read_line(&mut reply)?;
    Ok(reply.trim_end() == "ok")
}

/// Answers later launches on a background thread; calls `show` when one asks
/// to show the window.
pub fn serve(listener: TcpListener, show: impl Fn() + Send + 'static) {
    serve_as(listener, user(), show);
}

fn serve_as(listener: TcpListener, me: String, show: impl Fn() + Send + 'static) {
    let spawned = std::thread::Builder::new()
        .name("single-instance".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if answer(stream, &me) == Some(Request::Show) {
                    show();
                }
            }
        });
    if let Err(e) = spawned {
        eprintln!("single-instance guard not started: {e}");
    }
}

/// Handles one connection; returns the request if it came from our user.
fn answer(mut stream: TcpStream, me: &str) -> Option<Request> {
    stream.set_read_timeout(Some(TIMEOUT)).ok()?;
    stream.set_write_timeout(Some(TIMEOUT)).ok()?;
    let mut line = String::new();
    BufReader::new(stream.try_clone().ok()?)
        .take(MAX_LINE)
        .read_line(&mut line)
        .ok()?;
    let mut words = line.trim_end().splitn(3, ' ');
    let request = match (words.next(), words.next()) {
        (Some(GREETING), Some("show")) => Request::Show,
        (Some(GREETING), Some("ping")) => Request::Ping,
        _ => return None,
    };
    let same_user = words.next() == Some(me);
    let _ = writeln!(stream, "{}", if same_user { "ok" } else { "other" });
    same_user.then_some(request)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    /// A free loopback port for one test.
    fn free_port() -> u16 {
        TcpListener::bind(address(0))
            .and_then(|l| l.local_addr())
            .map(|a| a.port())
            .unwrap()
    }

    #[test]
    fn a_second_launch_of_the_same_user_shows_the_first() {
        let port = free_port();
        let Instance::First(listener) = claim_on(port, Request::Show, "alex") else {
            panic!("the first launch must own the port");
        };
        let (tx, shown) = mpsc::channel();
        serve_as(listener, "alex".into(), move || {
            let _ = tx.send(());
        });

        assert!(matches!(
            claim_on(port, Request::Show, "alex"),
            Instance::AlreadyRunning
        ));
        shown.recv_timeout(TIMEOUT * 2).expect("window shown");

        // Autostart only checks; nothing is shown.
        assert!(matches!(
            claim_on(port, Request::Ping, "alex"),
            Instance::AlreadyRunning
        ));
        assert!(shown.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn another_users_ui_or_program_does_not_block_the_launch() {
        let port = free_port();
        let Instance::First(listener) = claim_on(port, Request::Show, "alex") else {
            panic!("the first launch must own the port");
        };
        serve_as(listener, "alex".into(), || {});
        assert!(matches!(
            claim_on(port, Request::Show, "sam"),
            Instance::Unguarded
        ));

        // Something unrelated holds the port and never answers.
        let port = free_port();
        let _other = TcpListener::bind(address(port)).unwrap();
        assert!(matches!(
            claim_on(port, Request::Show, "alex"),
            Instance::Unguarded
        ));
    }
}
