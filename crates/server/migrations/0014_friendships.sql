CREATE TABLE friendships (
    sender BIGINT NOT NULL REFERENCES characters ON DELETE CASCADE,
    recipient BIGINT NOT NULL REFERENCES characters ON DELETE CASCADE,
    accepted BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (sender, recipient),
    CHECK (sender <> recipient)
);

CREATE UNIQUE INDEX friendships_pair
    ON friendships (LEAST(sender, recipient), GREATEST(sender, recipient));
