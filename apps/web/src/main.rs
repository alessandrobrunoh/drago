//! `DATABASE_URL=postgres://... cargo run -p drago-web`
//!
//! The public API of the site: the wiki and the markets. `DRAGO_WEB` says where
//! it listens, `127.0.0.1:4800` if missing. It does not encrypt, so only the
//! program that answers in HTTPS must be able to reach it.

use std::{
    env,
    error::Error,
    net::{Ipv4Addr, SocketAddr},
};

use tokio::net::TcpListener;

/// Where it listens without `DRAGO_WEB`.
const PORT: u16 = 4800;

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
    let router = drago_web::router(drago_web::pool(&database)?);
    let listener = TcpListener::bind(address).await?;
    tracing::info!("in ascolto su {address}");
    axum::serve(listener, router).await?;
    Ok(())
}
