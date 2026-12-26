-- What a character keeps in the vault of a city. It starts empty.
ALTER TABLE items
    ADD COLUMN vault smallint CHECK (vault BETWEEN 0 AND 47),
    ADD COLUMN vault_city text,
    ADD CHECK ((vault IS NULL) = (vault_city IS NULL)),
    -- Still in one place only.
    DROP CONSTRAINT items_check,
    ADD CONSTRAINT items_one_place CHECK (num_nonnulls(bag, worn, vault) = 1),
    ADD UNIQUE (owner, vault_city, vault) DEFERRABLE INITIALLY DEFERRED;
