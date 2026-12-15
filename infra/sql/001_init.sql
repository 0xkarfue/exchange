CREATE TABLE balances (
    user_id BIGINT NOT NULL,
    asset_id BIGINT NOT NULL,
    available NUMERIC(40, 0) NOT NULL DEFAULT 0,
    locked NUMERIC(40, 0) NOT NULL DEFAULT 0,
    updated_seq BIGINT NOT NULL,

    PRIMARY KEY (user_id, asset_id),
    CHECK (available >= 0),
    CHECK (locked >= 0)
);

CREATE TABLE ledger (
    seq BIGINT NOT NULL,
    leg SMALLINT NOT NULL,
    user_id BIGINT NOT NULL,
    asset_id BIGINT NOT NULL,
    d_available NUMERIC(40, 0) NOT NULL,
    d_locked NUMERIC(40, 0) NOT NULL,
    kind TEXT NOT NULL,
    order_id BIGINT,

    PRIMARY KEY (seq, leg)
);

CREATE INDEX idx_ledger_user_asset_seq
    ON ledger (user_id, asset_id, seq);

CREATE TABLE orders (
    id BIGINT NOT NULL,
    market_id BIGINT NOT NULL,
    user_id BIGINT NOT NULL,
    side TEXT NOT NULL,
    price NUMERIC(20, 0) NOT NULL,
    qty NUMERIC(20, 0) NOT NULL,
    remaining NUMERIC(20, 0) NOT NULL,
    status TEXT NOT NULL,
    created_seq BIGINT NOT NULL,
    created_ts BIGINT NOT NULL,
    updated_seq BIGINT NOT NULL,
    updated_ts BIGINT NOT NULL,

    PRIMARY KEY (id),

    CHECK (side IN ('Buy', 'Sell')),
    CHECK (status IN ('Open', 'PartiallyFilled', 'Filled', 'Cancelled'))
);

CREATE INDEX idx_orders_user_status
    ON orders (user_id, status);

CREATE INDEX idx_orders_market_status
    ON orders (market_id, status);

CREATE TABLE trades (
    trade_id BIGINT NOT NULL,
    market_id BIGINT NOT NULL,
    price NUMERIC(20, 0) NOT NULL,
    qty NUMERIC(20, 0) NOT NULL,
    maker_order_id BIGINT NOT NULL,
    taker_order_id BIGINT NOT NULL,
    maker_user_id BIGINT NOT NULL,
    taker_user_id BIGINT NOT NULL,
    taker_side TEXT NOT NULL,
    seq BIGINT NOT NULL,
    ts BIGINT NOT NULL,

    PRIMARY KEY (trade_id),

    CHECK (taker_side IN ('Buy', 'Sell'))
);

CREATE INDEX idx_trades_market_trade_id
    ON trades (market_id, trade_id DESC);

CREATE TABLE rejects (
    seq BIGINT NOT NULL,
    user_id BIGINT NOT NULL,
    reason TEXT NOT NULL,
    req TEXT NOT NULL,
    ts BIGINT NOT NULL,

    PRIMARY KEY (seq)
);

CREATE TABLE pipeline_state (
    name TEXT PRIMARY KEY,
    last_seq BIGINT NOT NULL,
    last_stream_id TEXT NOT NULL
);

INSERT INTO pipeline_state (name, last_seq, last_stream_id)
VALUES ('db-writer', 0, '0');