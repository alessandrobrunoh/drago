-- Rune belongs to an individual item, not its owner or equipment slot.
-- Existing rows (and classic items) start without a rune.
ALTER TABLE items ADD COLUMN rune text;
