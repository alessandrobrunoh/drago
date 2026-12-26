-- Everybody starts with a horse: who was here before gets one too, ready to be
-- called. Nobody can have anything in that place yet.
WITH horses AS (
    INSERT INTO items (id, owner, kind, worn, choice)
    SELECT gen_random_uuid(), id, 'horse', 'mount', 0 FROM characters
    RETURNING id, kind, owner
)
INSERT INTO item_log (item, kind, character, is_gain)
SELECT id, kind, owner, true FROM horses;
