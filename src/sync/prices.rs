use std::collections::HashMap;

use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};

use crate::market_data::{AssetId, MarketDataStore, PriceKind, PricePoint};

use super::SyncResult;

/// Persist any prices included in a [`SyncResult`] (typically provided by synchronizers).
pub async fn store_sync_prices(result: &SyncResult, store: &dyn MarketDataStore) -> Result<usize> {
    let mut latest_seen: HashMap<(AssetId, NaiveDate, PriceKind), DateTime<Utc>> = HashMap::new();
    let mut to_store: Vec<PricePoint> = Vec::new();

    for (_, account_balances) in &result.balances {
        for sb in account_balances.balances() {
            if let Some(price) = &sb.price {
                let key = (price.asset_id.clone(), price.as_of_date, price.kind);
                if let Some(&seen_ts) = latest_seen.get(&key) {
                    if seen_ts >= price.timestamp {
                        continue;
                    }
                } else if let Some(existing) = store
                    .get_price(&price.asset_id, price.as_of_date, price.kind)
                    .await?
                {
                    if existing.timestamp >= price.timestamp {
                        latest_seen.insert(key, existing.timestamp);
                        continue;
                    }
                }
                latest_seen.insert(key, price.timestamp);
                to_store.push(price.clone());
            }
        }
    }

    if !to_store.is_empty() {
        store.put_prices(&to_store).await?;
    }

    Ok(to_store.len())
}
