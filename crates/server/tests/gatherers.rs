//! Whether the database keeps up with many people who gather at the same time:
//! every piece is a save.
//!
//! `cargo test --release -p drago-server-lib --test gatherers -- --ignored --nocapture`

mod common;

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use common::Database;
use drago_rules::items::{catalog::ItemId, inventory::Item};
use drago_server::storage::{Work, create_account, keep, load, number_items, open};
use tokio::sync::mpsc::unbounded_channel;

const PEOPLE: usize = 50;
/// The best tool on the easiest material takes a piece in this time.
const EVERY: Duration = Duration::from_millis(500);
/// Pieces for each person: one minute of work.
const ROUNDS: usize = 120;
/// Longest accepted wait after the last save.
const LONGEST: Duration = Duration::from_secs(2);

#[test]
#[ignore = "measures time: run it alone and in release"]
fn fifty_people_gather_for_a_minute() {
    let database = Database::new();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let pool = open(&database.url()).await.unwrap();
        let mut people = Vec::new();
        for index in 0..PEOPLE {
            let name = format!("Persona{index}");
            let id = create_account(&pool, &name, "impronta").await.unwrap();
            people.push(load(&pool, id).await.unwrap());
        }
        let (work, to_do) = unbounded_channel();
        let (tell, _news) = unbounded_channel();
        let keeper = tokio::spawn(keep(pool.clone(), to_do, tell));

        let mut clock = tokio::time::interval(EVERY);
        for _ in 0..ROUNDS {
            clock.tick().await;
            for person in &mut people {
                assert!(person.inventory.add(Item::new(ItemId::LightWood)));
                number_items(&mut person.inventory);
                let save = Work::Save(Box::new(person.clone().into()));
                assert!(work.send(save).is_ok());
            }
        }

        let start = Instant::now();
        let (done, finished) = mpsc::channel();
        assert!(work.send(Work::Finish(done)).is_ok());
        // This thread only waits: the saves run on the others.
        finished.recv_timeout(Duration::from_secs(120)).unwrap();
        let wait = start.elapsed();
        println!("last saves written after {wait:?}");

        drop(work);
        keeper.await.unwrap();
        for person in &people {
            assert_eq!(&load(&pool, person.id).await.unwrap(), person);
        }
        pool.close().await;
        assert!(wait <= LONGEST, "{wait:?}");
    });
}
