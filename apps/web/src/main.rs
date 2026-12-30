//! `DATABASE_URL=postgres://... cargo run -p drago-web`
//!
//! The site, with its API: the wiki, the markets and the accounts.
//! - `DRAGO_WEB`: where it listens, `127.0.0.1:4800` if missing. It does not
//!   encrypt, so only the program that answers in HTTPS must be able to reach it;
//! - `DRAGO_SITE`: folder of the built site, `site/dist` if missing.

use std::{
    env,
    error::Error,
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
};

use tokio::net::TcpListener;

/// Where it listens without `DRAGO_WEB`.
const PORT: u16 = 4800;
/// Where `npm run build` leaves the site.
const SITE: &str = "site/dist";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();
    let database = env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL manca: indica il database PostgreSQL da usare")?;
    let address = match env::var("DRAGO_WEB") {
        Ok(address) => address
            .parse()
            .map_err(|_| "DRAGO_WEB deve essere un indirizzo con la porta")?,
        Err(_) => SocketAddr::from((Ipv4Addr::LOCALHOST, PORT)),
    };
    let site = env::var_os("DRAGO_SITE").map_or_else(|| PathBuf::from(SITE), PathBuf::from);
    let router = drago_web::router(
        drago_web::pool(&database)?,
        drago_web::writing_pool(&database)?,
        &site,
    );
    let stop = asked_to_stop()?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!("in ascolto su {address}");
    axum::serve(listener, router)
        .with_graceful_shutdown(stop)
        .await?;
    Ok(())
}

/// Ctrl+C, or what stops a container. Its first program gets no default for
/// them: without this it would only be killed.
#[cfg(unix)]
fn asked_to_stop() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

#[cfg(not(unix))]
fn asked_to_stop() -> io::Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
