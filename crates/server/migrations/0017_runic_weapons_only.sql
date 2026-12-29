-- Only the runic weapons stay in the game. Every old one becomes the runic one of
-- its kind and tier, with the rune of the table. It stays the same item: owner,
-- place, rarity, durability and signature do not change.
CREATE TEMPORARY TABLE converted_weapons (
    old text PRIMARY KEY,
    new text NOT NULL,
    rune text NOT NULL
) ON COMMIT DROP;

INSERT INTO converted_weapons (old, new, rune)
SELECT family.old || tier.suffix, family.new || tier.suffix, family.rune
FROM (VALUES
    -- Swords, axes, spears and daggers.
    ('sword', 'runic_sabre', 'fire_rune'),
    ('crescent_blade', 'runic_sabre', 'fire_rune'),
    ('lava_blade', 'runic_sabre', 'fire_rune'),
    ('log_axe', 'runic_sabre', 'fire_rune'),
    ('wheel_axe', 'runic_sabre', 'fire_rune'),
    ('stag_axe', 'runic_sabre', 'fire_rune'),
    ('dragon_spear', 'runic_sabre', 'fire_rune'),
    ('banner_spear', 'runic_sabre', 'fire_rune'),
    ('harpoon', 'runic_sabre', 'fire_rune'),
    ('fangs', 'runic_sabre', 'fire_rune'),
    ('thorn', 'runic_sabre', 'fire_rune'),
    ('shears', 'runic_sabre', 'fire_rune'),
    -- Maces.
    ('mace', 'runic_flamberge', 'stone_rune'),
    ('war_bell', 'runic_flamberge', 'stone_rune'),
    ('anvil', 'runic_flamberge', 'stone_rune'),
    -- Bows.
    ('bow', 'runic_recurve', 'fire_rune'),
    ('bone_bow', 'runic_recurve', 'fire_rune'),
    ('hunting_harp', 'runic_recurve', 'fire_rune'),
    -- Crossbows.
    ('crossbow', 'runic_longbow', 'fire_rune'),
    ('nailer', 'runic_longbow', 'fire_rune'),
    ('bellows', 'runic_longbow', 'fire_rune'),
    -- Fire, frost and shadow.
    ('fire_staff', 'runic_rod', 'fire_rune'),
    ('brazier', 'runic_rod', 'fire_rune'),
    ('lava_lantern', 'runic_rod', 'fire_rune'),
    ('frost_staff', 'runic_rod', 'fire_rune'),
    ('icicle', 'runic_rod', 'fire_rune'),
    ('winter_mirror', 'runic_rod', 'fire_rune'),
    ('shadow_staff', 'runic_rod', 'fire_rune'),
    ('ash_book', 'runic_rod', 'fire_rune'),
    ('raven_perch', 'runic_rod', 'fire_rune'),
    -- Holy and nature.
    ('holy_staff', 'runic_crook', 'holy_rune'),
    ('dawn_chime', 'runic_crook', 'holy_rune'),
    ('reliquary', 'runic_crook', 'holy_rune'),
    ('root_staff', 'runic_crook', 'holy_rune'),
    ('hive', 'runic_crook', 'holy_rune'),
    ('mushroom_staff', 'runic_crook', 'holy_rune')
) AS family (old, new, rune)
CROSS JOIN (VALUES (''), ('_2'), ('_3')) AS tier (suffix);

-- The open orders on them end as if their owner had cancelled them. What was on
-- sale waits to be collected at its market,
UPDATE items SET
    market_order = NULL,
    collector = market_orders.owner,
    collect_market = market_orders.market
FROM market_orders
JOIN converted_weapons ON converted_weapons.old = market_orders.kind
WHERE items.market_order = market_orders.id;

-- and who was buying gets the locked Gold back. The fees stay paid.
UPDATE characters SET gold = characters.gold + refund.gold
FROM (
    SELECT owner, sum(locked_gold)::bigint AS gold
    FROM market_orders
    JOIN converted_weapons ON converted_weapons.old = market_orders.kind
    GROUP BY owner
) AS refund
WHERE characters.id = refund.owner;

DELETE FROM market_orders USING converted_weapons
WHERE market_orders.kind = converted_weapons.old;

-- The chosen spells were those of the old weapon. The rune is whole even on a
-- very worn one: a repair can never mend a broken rune, and nobody broke this one.
-- Past trades and the item log keep the old names: they are history.
UPDATE items SET
    kind = converted_weapons.new,
    rune = converted_weapons.rune,
    rune_broken = false,
    spells = '{}'
FROM converted_weapons
WHERE items.kind = converted_weapons.old;

-- The emblems of the guilds and the icons of the tabs were weapons too.
UPDATE guilds SET emblem = converted_weapons.new
FROM converted_weapons
WHERE guilds.emblem = converted_weapons.old;

UPDATE vault_tabs SET icon = converted_weapons.new
FROM converted_weapons
WHERE vault_tabs.icon = converted_weapons.old;

UPDATE characters SET main_tab_icon = converted_weapons.new
FROM converted_weapons
WHERE characters.main_tab_icon = converted_weapons.old;
