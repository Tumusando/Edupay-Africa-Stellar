-- Foundation schema only. Payment execution and ledger reconciliation are intentionally not implemented.
CREATE TABLE IF NOT EXISTS schema_metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO schema_metadata (key, value)
VALUES ('edupay_africa_stellar_schema', 'foundation')
ON CONFLICT (key) DO NOTHING;
