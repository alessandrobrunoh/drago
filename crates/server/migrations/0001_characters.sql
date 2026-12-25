CREATE TABLE accounts (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name text NOT NULL,
    -- Argon2id fingerprint: the password itself is never kept.
    password text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- "Anna" and "anna" are the same name.
CREATE UNIQUE INDEX accounts_name ON accounts (lower(name));

CREATE TABLE characters (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account bigint NOT NULL UNIQUE REFERENCES accounts,
    name text NOT NULL,
    -- Missing: the starting point of the map.
    x real,
    y real,
    -- Missing: full.
    health real,
    saved_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((x IS NULL) = (y IS NULL))
);

-- One row for each item, so it can only have one owner.
CREATE TABLE items (
    id uuid PRIMARY KEY,
    owner bigint NOT NULL REFERENCES characters,
    -- Name of the item in the code. What it does is not kept here.
    kind text NOT NULL,
    bag smallint,
    worn text,
    choice smallint NOT NULL,
    CHECK (num_nonnulls(bag, worn) = 1),
    -- Checked at the end of a save: two items can swap places.
    UNIQUE (owner, bag) DEFERRABLE INITIALLY DEFERRED,
    UNIQUE (owner, worn) DEFERRABLE INITIALLY DEFERRED
);

-- Who got or lost which item, and when.
CREATE TABLE item_log (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    item uuid NOT NULL,
    kind text NOT NULL,
    character bigint NOT NULL REFERENCES characters,
    is_gain boolean NOT NULL,
    at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX item_log_item ON item_log (item);
