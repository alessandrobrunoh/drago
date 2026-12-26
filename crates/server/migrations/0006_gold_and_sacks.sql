-- The money of the game. Who was here before starts with the same as the others.
ALTER TABLE characters
    ADD COLUMN gold bigint NOT NULL DEFAULT 1000 CHECK (gold >= 0);

-- What the fallen left on the ground, until somebody takes it or its time ends.
CREATE TABLE sacks (
    id uuid PRIMARY KEY,
    -- Who left it.
    name text NOT NULL,
    x real NOT NULL,
    y real NOT NULL,
    gold bigint NOT NULL CHECK (gold >= 0),
    -- Left before it disappears. They do not pass while the server is off.
    seconds real NOT NULL
);

-- An item belongs to a character or is in a sack, never both.
ALTER TABLE items
    ALTER COLUMN owner DROP NOT NULL,
    ADD COLUMN sack uuid REFERENCES sacks,
    DROP CONSTRAINT items_one_place,
    ADD CONSTRAINT items_one_place CHECK (num_nonnulls(bag, worn, vault, sack) = 1),
    ADD CONSTRAINT items_one_holder CHECK (num_nonnulls(owner, sack) = 1);

CREATE INDEX items_sack ON items (sack) WHERE sack IS NOT NULL;

-- All the Gold that ever appeared or left the game, by reason.
CREATE TABLE gold_totals (
    reason text PRIMARY KEY,
    amount bigint NOT NULL CHECK (amount >= 0)
);

INSERT INTO gold_totals (reason, amount)
SELECT 'start', coalesce(sum(gold), 0) FROM characters;
