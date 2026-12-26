-- Orders that wait for another person.
CREATE TABLE market_orders (
    -- Given by the game: lower numbers came first.
    id bigint PRIMARY KEY,
    market text NOT NULL,
    owner bigint NOT NULL REFERENCES characters,
    side text NOT NULL CHECK (side IN ('sell', 'buy')),
    kind text NOT NULL,
    -- Of one piece.
    price integer NOT NULL CHECK (price > 0),
    -- Pieces still to sell or to buy.
    quantity integer NOT NULL CHECK (quantity > 0),
    -- Gold of who buys. Who sells has items here instead.
    locked_gold bigint NOT NULL,
    -- Hundredths of a percentage, and what it was counted on.
    fee_rate integer NOT NULL CHECK (fee_rate >= 0),
    sold_value bigint NOT NULL CHECK (sold_value >= 0),
    fees_paid bigint NOT NULL CHECK (fees_paid >= 0),
    created_at timestamptz NOT NULL,
    CHECK (locked_gold = CASE side
        WHEN 'buy' THEN price::bigint * quantity
        ELSE 0
    END)
);

-- An item on sale is in its order. One that waits to be collected belongs to
-- somebody already, but it is still at the market.
ALTER TABLE items
    ADD COLUMN market_order bigint REFERENCES market_orders,
    ADD COLUMN collector bigint REFERENCES characters,
    ADD COLUMN collect_market text,
    DROP CONSTRAINT items_one_place,
    DROP CONSTRAINT items_one_holder,
    ADD CONSTRAINT items_one_place
        CHECK (num_nonnulls(bag, worn, vault, sack, market_order, collector) = 1),
    ADD CONSTRAINT items_one_holder
        CHECK (num_nonnulls(owner, sack, market_order, collector) = 1),
    ADD CONSTRAINT items_collect_market
        CHECK ((collector IS NULL) = (collect_market IS NULL));

CREATE INDEX items_market_order ON items (market_order) WHERE market_order IS NOT NULL;
CREATE INDEX items_collector ON items (collector) WHERE collector IS NOT NULL;

-- Every sale, for the last price and to look into a dispute.
CREATE TABLE trades (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    market text NOT NULL,
    kind text NOT NULL,
    quantity integer NOT NULL,
    price integer NOT NULL,
    buyer bigint NOT NULL REFERENCES characters,
    seller bigint NOT NULL REFERENCES characters,
    fees bigint NOT NULL,
    at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX trades_last ON trades (market, kind, id DESC);

-- The last save that added something, such as the Gold for a person who is not
-- playing. Repeated after a lost answer, it must not add it again.
CREATE TABLE last_addition (
    is_only boolean PRIMARY KEY DEFAULT true CHECK (is_only),
    id uuid NOT NULL
);

INSERT INTO last_addition (id) VALUES (gen_random_uuid());
