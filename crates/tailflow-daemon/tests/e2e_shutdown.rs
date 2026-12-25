//! End-to-end: the daemon exits promptly on SIGTERM, with its history closed
//! cleanly, whatever its stdin and its clients are doing. Unix-only (signals).
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// A running daemon, killed and reaped if a test fails before it stops.
struct Daemon {
    child: Child,
    port: u16,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        // Both fail harmlessly once the daemon has exited and been reaped.
        let _already_exited = self.child.kill();
        let _already_reaped = self.child.wait();
    }
}

/// Starts a daemon following an empty log file and waits for `/health`.
fn start(dir: &Path, stdin: Stdio) -> Daemon {
    let log = dir.join("app.log");
    std::fs::write(&log, "").unwrap();
    let port = free_port();
    let child = Command::new(env!("CARGO_BIN_EXE_tailflow-daemon"))
        .arg("--port")
        .arg(port.to_string())
        .arg("--file")
        .arg(&log)
        .current_dir(dir)
        .env("TAILFLOW_DATA_DIR", dir.join("data"))
        .stdin(stdin)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let daemon = Daemon { child, port };
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)) {
            write!(
                s,
                "GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut reply = String::new();
            if s.read_to_string(&mut reply).is_ok() && reply.contains("200 OK") {
                return daemon;
            }
        }
        assert!(Instant::now() < deadline, "daemon did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// SIGTERM, then the exit must come within `limit` with status 0.
fn assert_stops(daemon: &mut Daemon, limit: Duration) {
    let sent = Command::new("kill")
        .args(["-TERM", &daemon.child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let start = Instant::now();
    loop {
        if let Some(status) = daemon.child.try_wait().unwrap() {
            assert!(status.success(), "exit status {status}");
            return;
        }
        assert!(
            start.elapsed() < limit,
            "daemon still running {limit:?} after SIGTERM"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The next start prints a notice when the previous run did not close cleanly.
fn assert_previous_run_was_clean(dir: &Path) {
    let mut next = start(dir, Stdio::null());
    assert_stops(&mut next, Duration::from_secs(20));
    let mut stderr = String::new();
    next.child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    assert!(!stderr.contains("without a clean shutdown"), "{stderr}");
}

/// A parent (an IDE, Node's `spawn`, an agent's background task) often leaves
/// the daemon's stdin an open pipe and never writes to it.
#[test]
fn an_idle_stdin_pipe_does_not_keep_the_process_alive() {
    let dir = tempfile::tempdir().unwrap();
    let mut daemon = start(dir.path(), Stdio::piped());
    // Held open until after the daemon has exited (`wait` would close it).
    let stdin = daemon.child.stdin.take();
    assert_stops(&mut daemon, Duration::from_secs(20));
    drop(stdin);
    assert_previous_run_was_clean(dir.path());
}

#[test]
fn an_unfinished_request_does_not_block_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let mut daemon = start(dir.path(), Stdio::null());
    let mut client = TcpStream::connect(("127.0.0.1", daemon.port)).unwrap();
    client
        .write_all(b"GET /health HTTP/1.1\r\nHost: 127")
        .unwrap();
    std::thread::sleep(Duration::from_millis(300)); // let the server read it
    assert_stops(&mut daemon, Duration::from_secs(20));
    drop(client);
    assert_previous_run_was_clean(dir.path());
}
