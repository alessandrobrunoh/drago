-- The members of the two sides of the siege test are not those of a guild.
ALTER TABLE guild_members RENAME TO siege_sides;

-- Guilds of people. Colors are the 8 of the tabs, times are seconds from 1970.
CREATE TABLE guilds (
    id bigint PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 3 AND 24),
    color smallint NOT NULL CHECK (color BETWEEN 0 AND 7),
    emblem text NOT NULL,
    message text NOT NULL CHECK (char_length(message) <= 120),
    created bigint NOT NULL
);

CREATE UNIQUE INDEX guilds_name ON guilds (lower(name));

-- The highest role has position 0.
CREATE TABLE guild_roles (
    guild bigint NOT NULL REFERENCES guilds ON DELETE CASCADE,
    id smallint NOT NULL CHECK (id BETWEEN 0 AND 255),
    position smallint NOT NULL CHECK (position >= 0),
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 16),
    color smallint NOT NULL CHECK (color BETWEEN 0 AND 7),
    permissions integer NOT NULL CHECK (permissions BETWEEN 0 AND 65535),
    PRIMARY KEY (guild, id)
);

-- A character is in one guild at most.
CREATE TABLE guild_people (
    member bigint PRIMARY KEY REFERENCES characters,
    guild bigint NOT NULL REFERENCES guilds ON DELETE CASCADE,
    position smallint NOT NULL CHECK (position >= 0),
    name text NOT NULL,
    role smallint NOT NULL CHECK (role BETWEEN 0 AND 255),
    joined bigint NOT NULL,
    last_seen bigint NOT NULL
);

CREATE INDEX guild_people_guild ON guild_people (guild);

-- What was done in a guild. Names are those of when it happened, and only the
-- columns that the kind of line needs are filled.
CREATE TABLE guild_log (
    guild bigint NOT NULL REFERENCES guilds ON DELETE CASCADE,
    number bigint NOT NULL,
    at bigint NOT NULL,
    who text NOT NULL,
    kind text NOT NULL,
    person text,
    role text,
    tab text,
    item text,
    count bigint,
    gold bigint,
    PRIMARY KEY (guild, number)
);

CREATE INDEX guild_log_at ON guild_log (at);

-- Put out of a guild while away, and not told yet.
CREATE TABLE guild_expelled (
    member bigint PRIMARY KEY REFERENCES characters,
    guild text NOT NULL
);

-- The tabs of the vault after the first one, of a person or of a guild.
CREATE TABLE vault_tabs (
    id bigint PRIMARY KEY,
    owner bigint REFERENCES characters,
    guild bigint REFERENCES guilds ON DELETE CASCADE,
    position integer NOT NULL CHECK (position >= 0),
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 16),
    icon text NOT NULL,
    color smallint NOT NULL CHECK (color BETWEEN 0 AND 7),
    CHECK (num_nonnulls(owner, guild) = 1)
);

CREATE INDEX vault_tabs_owner ON vault_tabs (owner) WHERE owner IS NOT NULL;
CREATE INDEX vault_tabs_guild ON vault_tabs (guild) WHERE guild IS NOT NULL;

-- What each role may do with a tab of a guild.
CREATE TABLE tab_access (
    tab bigint NOT NULL REFERENCES vault_tabs ON DELETE CASCADE,
    role smallint NOT NULL CHECK (role BETWEEN 0 AND 255),
    position smallint NOT NULL CHECK (position >= 0),
    see boolean NOT NULL,
    put boolean NOT NULL,
    take boolean NOT NULL,
    PRIMARY KEY (tab, role)
);

-- The look of the first tab, when its owner changed it.
ALTER TABLE characters
    ADD COLUMN main_tab_name text CHECK (char_length(main_tab_name) BETWEEN 1 AND 16),
    ADD COLUMN main_tab_icon text,
    ADD COLUMN main_tab_color smallint CHECK (main_tab_color BETWEEN 0 AND 7),
    ADD CHECK (num_nonnulls(main_tab_name, main_tab_icon, main_tab_color) IN (0, 3));

-- An item in a tab has no other holder, as in a sack. The link to the tab is
-- checked at the end of a save: a guild that is disbanded goes away before its
-- last items are written where they went.
ALTER TABLE items
    ADD COLUMN tab bigint REFERENCES vault_tabs DEFERRABLE INITIALLY DEFERRED,
    ADD COLUMN tab_slot smallint CHECK (tab_slot BETWEEN 0 AND 47),
    ADD CONSTRAINT items_tab_slot CHECK ((tab IS NULL) = (tab_slot IS NULL)),
    DROP CONSTRAINT items_one_place,
    DROP CONSTRAINT items_one_holder,
    ADD CONSTRAINT items_one_place
        CHECK (num_nonnulls(bag, worn, vault, sack, market_order, collector, tab) = 1),
    ADD CONSTRAINT items_one_holder
        CHECK (num_nonnulls(owner, sack, market_order, collector, tab) = 1),
    ADD UNIQUE (tab, tab_slot) DEFERRABLE INITIALLY DEFERRED;
