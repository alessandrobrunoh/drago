-- The statistics of the site read the last sales of a whole market.
CREATE INDEX trades_time ON trades (market, at);
