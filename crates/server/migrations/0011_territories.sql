-- The territory that guilds fight for: who owns it. Phase and core are not
-- kept: after a restart there is peace.
CREATE TABLE territories (
    id text PRIMARY KEY,
    owner text NOT NULL
);

-- The walls and gates that stand, with what is left of them. An empty slot has
-- no row.
CREATE TABLE territory_pieces (
    territory text NOT NULL REFERENCES territories ON DELETE CASCADE,
    slot smallint NOT NULL CHECK (slot >= 0),
    health real NOT NULL CHECK (health > 0),
    PRIMARY KEY (territory, slot)
);

-- A character belongs to one guild at most.
CREATE TABLE guild_members (
    member bigint PRIMARY KEY REFERENCES characters,
    guild text NOT NULL,
    rank text NOT NULL CHECK (rank IN ('leader', 'recruit'))
);
