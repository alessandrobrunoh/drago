use drago_rules::social::{Friends, Friendship};
use sqlx::{PgConnection, PgPool, Row};

pub(super) async fn write(
    db: &mut PgConnection,
    changes: &[((u64, u64), Option<Friendship>)],
) -> Result<(), sqlx::Error> {
    for ((a, b), link) in changes {
        sqlx::query("DELETE FROM friendships WHERE (sender, recipient) IN (($1, $2), ($2, $1))")
            .bind(*a as i64)
            .bind(*b as i64)
            .execute(&mut *db)
            .await?;
        if let Some(link) = link {
            sqlx::query(
                "INSERT INTO friendships (sender, recipient, accepted) VALUES ($1, $2, $3)",
            )
            .bind(link.from as i64)
            .bind(link.to as i64)
            .bind(link.accepted)
            .execute(&mut *db)
            .await?;
        }
    }
    Ok(())
}

pub(super) async fn load(pool: &PgPool) -> Result<Friends, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT sender, recipient, a.name AS from_name, b.name AS to_name, accepted
         FROM friendships
         JOIN characters a ON a.id = sender
         JOIN characters b ON b.id = recipient",
    )
    .fetch_all(pool)
    .await?;
    let links = rows
        .iter()
        .map(|row| {
            Ok(Friendship {
                from: row.try_get::<i64, _>("sender")? as u64,
                to: row.try_get::<i64, _>("recipient")? as u64,
                from_name: row.try_get("from_name")?,
                to_name: row.try_get("to_name")?,
                accepted: row.try_get("accepted")?,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    Ok(Friends::restored(links))
}
