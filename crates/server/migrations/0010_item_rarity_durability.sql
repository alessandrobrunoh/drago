-- Rarity and wear belong to an individual item, like its rune. What was already
-- saved is Normal, whole and with its rune intact.
ALTER TABLE items
    ADD COLUMN rarity text NOT NULL DEFAULT 'normal',
    -- Hundredths of a percentage: from 1% to 100%.
    ADD COLUMN durability smallint NOT NULL DEFAULT 10000
        CHECK (durability BETWEEN 100 AND 10000),
    ADD COLUMN rune_broken boolean NOT NULL DEFAULT false;
