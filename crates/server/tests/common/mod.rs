//! A PostgreSQL server made for one test and thrown away with it. It never
//! touches the databases of the person running the tests.
#![allow(dead_code)]

use std::{
    fs,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

pub struct Database {
    folder: PathBuf,
    port: u16,
}

impl Database {
    /// Needs the programs of PostgreSQL in the `PATH`.
    pub fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "postgres-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&folder);
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .and_then(|socket| socket.local_addr())
            .expect("a free port")
            .port();
        run(Command::new("initdb")
            .args(["--username=drago", "--auth=trust", "--encoding=UTF8"])
            .args(["--locale=C", "--no-sync", "--pgdata"])
            .arg(&folder));
        let database = Self { folder, port };
        database.start();
        database
    }

    pub fn url(&self) -> String {
        format!("postgres://drago@127.0.0.1:{}/postgres", self.port)
    }

    /// Changes the tables directly.
    pub fn execute(&self, statement: &str) {
        run(Command::new("psql")
            .args(["--set=ON_ERROR_STOP=1", "--command", statement])
            .arg(self.url()));
    }

    pub fn start(&self) {
        let options = format!(
            "-p {} -c listen_addresses=127.0.0.1 -c unix_socket_directories='' -c fsync=off",
            self.port
        );
        run(Command::new("pg_ctl")
            .args(["start", "--wait", "--options", &options, "--log"])
            .arg(self.folder.join("log.txt"))
            .arg("--pgdata")
            .arg(&self.folder));
    }

    pub fn stop(&self) {
        run(&mut self.stop_command());
    }

    fn stop_command(&self) -> Command {
        let mut command = Command::new("pg_ctl");
        command
            .args(["stop", "--mode=immediate", "--pgdata"])
            .arg(&self.folder);
        command
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        let _ = self.stop_command().output();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn run(command: &mut Command) {
    // `pg_ctl` leaves the server running: it must not keep our output open.
    let status = command
        .env("LC_ALL", "C")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap_or_else(|problem| panic!("PostgreSQL is needed for this test: {problem}"));
    assert!(status.success(), "{command:?} failed");
}
