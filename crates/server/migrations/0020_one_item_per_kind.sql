-- One sword, one bow, one staff, one helmet, one armour and one pair of shoes
-- stay in the game. Every other one becomes the one of its kind and tier. It
-- stays the same item: owner, place, rarity, durability, signature and rune do
-- not change.
CREATE TEMPORARY TABLE converted_items (
    old text PRIMARY KEY,
    new text NOT NULL
) ON COMMIT DROP;

INSERT INTO converted_items (old, new)
SELECT family.old || tier.suffix, family.new || tier.suffix
FROM (VALUES
    ('runic_flamberge', 'runic_sabre'),
    ('runic_recurve', 'runic_longbow'),
    ('runic_crook', 'runic_rod'),
    ('cloth_hood', 'plate_helmet'),
    ('ice_helmet', 'plate_helmet'),
    ('leather_helmet', 'plate_helmet'),
    ('cloth_robe', 'plate_armor'),
    ('leather_jacket', 'plate_armor'),
    ('cloth_sandals', 'plate_boots'),
    ('leather_boots', 'plate_boots')
) AS family (old, new)
CROSS JOIN (VALUES (''), ('_2'), ('_3')) AS tier (suffix);

-- The open orders on them end as if their owner had cancelled them. What was on
-- sale waits to be collected at its market,
UPDATE items SET
    market_order = NULL,
    collector = market_orders.owner,
    collect_market = market_orders.market
FROM market_orders
JOIN converted_items ON converted_items.old = market_orders.kind
WHERE items.market_order = market_orders.id;

-- and who was buying gets the locked Gold back. The fees stay paid.
UPDATE characters SET gold = characters.gold + refund.gold
FROM (
    SELECT owner, sum(locked_gold)::bigint AS gold
    FROM market_orders
    JOIN converted_items ON converted_items.old = market_orders.kind
    GROUP BY owner
) AS refund
WHERE characters.id = refund.owner;

DELETE FROM market_orders USING converted_items
WHERE market_orders.kind = converted_items.old;

-- Past trades and the item log keep the old names: they are history.
UPDATE items SET kind = converted_items.new
FROM converted_items
WHERE items.kind = converted_items.old;

-- All the spells of weapons and armour are new, and some old names now belong to
-- another key: everybody chooses again.
UPDATE items SET spells = '{}'
FROM (VALUES
    ('runic_sabre'),
    ('runic_longbow'),
    ('runic_rod'),
    ('plate_helmet'),
    ('plate_armor'),
    ('plate_boots')
) AS kept (first)
CROSS JOIN (VALUES (''), ('_2'), ('_3')) AS tier (suffix)
WHERE items.kind = kept.first || tier.suffix;

UPDATE items SET spells = '{}' WHERE kind = 'wooden_sword';

-- The emblems of the guilds and the icons of the tabs were items too.
UPDATE guilds SET emblem = converted_items.new
FROM converted_items
WHERE guilds.emblem = converted_items.old;

UPDATE vault_tabs SET icon = converted_items.new
FROM converted_items
WHERE vault_tabs.icon = converted_items.old;

UPDATE characters SET main_tab_icon = converted_items.new
FROM converted_items
WHERE characters.main_tab_icon = converted_items.old;
