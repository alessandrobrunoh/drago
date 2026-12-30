CREATE TABLE combat_history (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    happened BIGINT NOT NULL,
    victim BIGINT NOT NULL REFERENCES characters,
    victim_name TEXT NOT NULL,
    victim_equipment TEXT[] NOT NULL,
    killer BIGINT REFERENCES characters,
    killer_name TEXT,
    killer_equipment TEXT[],
    fame_awarded BIGINT NOT NULL DEFAULT 0 CHECK (fame_awarded >= 0)
);

CREATE INDEX combat_history_victim ON combat_history (victim, id DESC);
CREATE INDEX combat_history_killer ON combat_history (killer, id DESC);
