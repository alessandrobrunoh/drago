-- Pieces of a material in one place. Everything else is always one, and so is
-- what was here before.
ALTER TABLE items ADD COLUMN quantity smallint NOT NULL DEFAULT 1
    CHECK (quantity BETWEEN 1 AND 99);

-- Name of who crafted the item. Missing for what nobody crafted: what was here
-- before, for example.
ALTER TABLE items ADD COLUMN created_by text;
