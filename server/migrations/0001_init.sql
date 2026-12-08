-- Cascade 服务端 schema（0001 初始迁移）
-- Sprint 1: accounts / tokens / devices / sync_entries + revision
-- Sprint 2 预留: subscriptions / entitlements（骨架已建，字段按客户端 wire 契约）

CREATE TABLE IF NOT EXISTS accounts (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    verified      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS devices (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email      TEXT NOT NULL REFERENCES accounts(email) ON DELETE CASCADE,
    device_id  TEXT NOT NULL UNIQUE,
    name       TEXT NOT NULL DEFAULT '',
    platform   TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS sessions (
    access_token  TEXT PRIMARY KEY,
    email         TEXT NOT NULL REFERENCES accounts(email) ON DELETE CASCADE,
    device_id     TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS sync_revision (
    email    TEXT PRIMARY KEY REFERENCES accounts(email) ON DELETE CASCADE,
    revision BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS sync_entries (
    email   TEXT NOT NULL REFERENCES accounts(email) ON DELETE CASCADE,
    key     TEXT NOT NULL,
    value   JSONB NOT NULL DEFAULT '{}'::jsonb,
    version BIGINT NOT NULL,
    deleted BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (email, key)
);

-- Sprint 2 骨架（订阅校验留接口，checkout/webhook 在 Sprint 2 接线）
CREATE TABLE IF NOT EXISTS plans (
    code        TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    price_minor BIGINT NOT NULL,          -- 分为单位（占位常量，等定价拍板）
    interval    TEXT NOT NULL DEFAULT 'month'
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email      TEXT NOT NULL REFERENCES accounts(email) ON DELETE CASCADE,
    plan_code  TEXT NOT NULL REFERENCES plans(code),
    starts_at  TIMESTAMPTZ NOT NULL,
    ends_at    TIMESTAMPTZ,               -- NULL = 未生效/永久
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS entitlements (
    email TEXT NOT NULL REFERENCES accounts(email) ON DELETE CASCADE,
    key   TEXT NOT NULL,
    value JSONB NOT NULL DEFAULT '{}'::jsonb,
    PRIMARY KEY (email, key)
);

-- Waffo 会员状态（sidecar webhook 写入；Rust 云服务 /me 读取决定权益档位）
CREATE TABLE IF NOT EXISTS waffo_memberships (
    buyer_email TEXT PRIMARY KEY,
    status TEXT NOT NULL DEFAULT 'pending',
    order_id TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO plans (code, name, price_minor, interval) VALUES
    ('free', 'Free', 0, 'month'),
    ('pro', 'Pro', 500, 'month')   -- 占位 $5/月（等 BOSS 拍板 $3/$5）
ON CONFLICT (code) DO NOTHING;
