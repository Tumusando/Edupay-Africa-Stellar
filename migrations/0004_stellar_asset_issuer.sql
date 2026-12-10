-- Stellar assets are identified by code + issuer. XLM keeps this field NULL;
-- issued assets such as USDC must carry the issuer account.
ALTER TABLE payment_intents ADD COLUMN IF NOT EXISTS asset_issuer TEXT;
ALTER TABLE payment_intents ADD CONSTRAINT payment_intents_asset_issuer_shape
    CHECK (asset_issuer IS NULL OR (length(asset_issuer) = 56 AND left(asset_issuer, 1) = 'G'));
