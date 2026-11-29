CREATE EXTENSION IF NOT EXISTS timescaledb;

CREATE TABLE elements (
    norad_cat_id INTEGER NOT NULL,
    epoch TIMESTAMPTZ NOT NULL,
    fetched_at TIMESTAMPTZ NOT NULL,
    raw_json JSONB NOT NULL,
    PRIMARY KEY (norad_cat_id, epoch)
) WITH (
    tsdb.hypertable,
    tsdb.partition_column = 'epoch',
    tsdb.chunk_interval = '1 month'
);
