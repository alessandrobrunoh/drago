-- What each one earned from the enemies. Everybody starts from nothing.
ALTER TABLE characters
    ADD COLUMN fame bigint NOT NULL DEFAULT 0 CHECK (fame >= 0);

-- The buffs that stay after a death, with the time left. It does not pass while
-- the character is out of the world.
CREATE TABLE character_statuses (
    owner bigint NOT NULL REFERENCES characters,
    kind text NOT NULL,
    seconds real NOT NULL CHECK (seconds > 0),
    PRIMARY KEY (owner, kind)
);
