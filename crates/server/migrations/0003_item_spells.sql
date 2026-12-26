-- Names of the chosen spells, one for each group of the item. A group without
-- a name has its first spell, so an empty list is a new item.
ALTER TABLE items ADD COLUMN spells text[] NOT NULL DEFAULT '{}';

-- Until now an item kept the place of its spell in a list of two.
UPDATE items SET spells = ARRAY[CASE
    WHEN kind IN ('leather_helmet', 'plate_helmet')
        THEN CASE choice WHEN 0 THEN 'purify' ELSE 'war_cry' END
    WHEN kind IN ('leather_jacket', 'plate_armor')
        THEN CASE choice WHEN 0 THEN 'stone_skin' ELSE 'regeneration' END
    ELSE CASE choice WHEN 0 THEN 'sprint' ELSE 'frost_field' END
END]
WHERE kind IN (
    'leather_helmet', 'plate_helmet',
    'leather_jacket', 'plate_armor',
    'leather_boots', 'plate_boots'
);

ALTER TABLE items DROP COLUMN choice;
