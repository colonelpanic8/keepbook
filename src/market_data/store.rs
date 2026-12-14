use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use chrono::NaiveDate;

use super::{AssetId, AssetRegistryEntry, FxRateKind, FxRatePoint, PriceKind, PricePoint};

#[async_trait::async_trait]
pub trait MarketDataStore: Send + Sync {
    async fn get_price(
        &self,
        asset_id: &AssetId,
        date: NaiveDate,
        kind: PriceKind,
    ) -> Result<Option<PricePoint>>;

    /// Get all prices for an asset across all time.
    async fn get_all_prices(&self, asset_id: &AssetId) -> Result<Vec<PricePoint>>;

    /// A shared view of the same history, for callers that only read it.
    ///
    /// Selecting one price copies the whole history otherwise, which a series
    /// of valuations repeats per point. Stores that already hold the history
    /// can hand out a share of it instead.
    async fn all_prices_shared(&self, asset_id: &AssetId) -> Result<Arc<Vec<PricePoint>>> {
        Ok(Arc::new(self.get_all_prices(asset_id).await?))
    }

    /// Whether [`Self::get_all_prices`] and [`Self::all_prices_shared`] return
    /// prices sorted ascending by `(as_of_date, timestamp)`.
    fn prices_sorted_by_date(&self) -> bool {
        false
    }

    async fn put_prices(&self, prices: &[PricePoint]) -> Result<()>;

    async fn get_fx_rate(
        &self,
        base: &str,
        quote: &str,
        date: NaiveDate,
        kind: FxRateKind,
    ) -> Result<Option<FxRatePoint>>;

    /// Get all FX rates for a currency pair across all time.
    async fn get_all_fx_rates(&self, base: &str, quote: &str) -> Result<Vec<FxRatePoint>>;

    /// A shared view of the same history. See [`Self::all_prices_shared`].
    async fn all_fx_rates_shared(&self, base: &str, quote: &str) -> Result<Arc<Vec<FxRatePoint>>> {
        Ok(Arc::new(self.get_all_fx_rates(base, quote).await?))
    }

    /// Whether [`Self::get_all_fx_rates`] and [`Self::all_fx_rates_shared`] return
    /// FX rates sorted ascending by `(as_of_date, timestamp)`.
    fn fx_rates_sorted_by_date(&self) -> bool {
        false
    }

    async fn put_fx_rates(&self, rates: &[FxRatePoint]) -> Result<()>;

    async fn get_asset_entry(&self, asset_id: &AssetId) -> Result<Option<AssetRegistryEntry>>;

    async fn upsert_asset_entry(&self, entry: &AssetRegistryEntry) -> Result<()>;
}

pub struct NullMarketDataStore;

#[async_trait::async_trait]
impl MarketDataStore for NullMarketDataStore {
    async fn get_price(
        &self,
        _asset_id: &AssetId,
        _date: NaiveDate,
        _kind: PriceKind,
    ) -> Result<Option<PricePoint>> {
        Ok(None)
    }

    async fn get_all_prices(&self, _asset_id: &AssetId) -> Result<Vec<PricePoint>> {
        Ok(Vec::new())
    }

    fn prices_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_prices(&self, _prices: &[PricePoint]) -> Result<()> {
        Ok(())
    }

    async fn get_fx_rate(
        &self,
        _base: &str,
        _quote: &str,
        _date: NaiveDate,
        _kind: FxRateKind,
    ) -> Result<Option<FxRatePoint>> {
        Ok(None)
    }

    async fn get_all_fx_rates(&self, _base: &str, _quote: &str) -> Result<Vec<FxRatePoint>> {
        Ok(Vec::new())
    }

    fn fx_rates_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_fx_rates(&self, _rates: &[FxRatePoint]) -> Result<()> {
        Ok(())
    }

    async fn get_asset_entry(&self, _asset_id: &AssetId) -> Result<Option<AssetRegistryEntry>> {
        Ok(None)
    }

    async fn upsert_asset_entry(&self, _entry: &AssetRegistryEntry) -> Result<()> {
        Ok(())
    }
}

#[derive(Default)]
pub struct MemoryMarketDataStore {
    prices: tokio::sync::Mutex<HashMap<(AssetId, NaiveDate, PriceKind), PricePoint>>,
    fx_rates: tokio::sync::Mutex<HashMap<(String, String, NaiveDate, FxRateKind), FxRatePoint>>,
    assets: tokio::sync::Mutex<HashMap<AssetId, AssetRegistryEntry>>,
}

impl MemoryMarketDataStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl MarketDataStore for MemoryMarketDataStore {
    async fn get_price(
        &self,
        asset_id: &AssetId,
        date: NaiveDate,
        kind: PriceKind,
    ) -> Result<Option<PricePoint>> {
        let prices = self.prices.lock().await;
        Ok(prices.get(&(asset_id.clone(), date, kind)).cloned())
    }

    async fn get_all_prices(&self, asset_id: &AssetId) -> Result<Vec<PricePoint>> {
        let prices = self.prices.lock().await;
        let mut items: Vec<PricePoint> = prices
            .iter()
            .filter(|((id, _, _), _)| id == asset_id)
            .map(|(_, p)| p.clone())
            .collect();
        sort_prices(&mut items);
        Ok(items)
    }

    fn prices_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_prices(&self, prices: &[PricePoint]) -> Result<()> {
        if prices.is_empty() {
            return Ok(());
        }
        let mut store = self.prices.lock().await;
        for price in prices {
            let key = (price.asset_id.clone(), price.as_of_date, price.kind);
            if store
                .get(&key)
                .is_none_or(|existing| existing.timestamp <= price.timestamp)
            {
                store.insert(key, price.clone());
            }
        }
        Ok(())
    }

    async fn get_fx_rate(
        &self,
        base: &str,
        quote: &str,
        date: NaiveDate,
        kind: FxRateKind,
    ) -> Result<Option<FxRatePoint>> {
        let fx_rates = self.fx_rates.lock().await;
        let base = base.trim().to_uppercase();
        let quote = quote.trim().to_uppercase();
        Ok(fx_rates.get(&(base, quote, date, kind)).cloned())
    }

    async fn get_all_fx_rates(&self, base: &str, quote: &str) -> Result<Vec<FxRatePoint>> {
        let fx_rates = self.fx_rates.lock().await;
        let base = base.trim().to_uppercase();
        let quote = quote.trim().to_uppercase();
        let mut items: Vec<FxRatePoint> = fx_rates
            .iter()
            .filter(|((b, q, _, _), _)| b == &base && q == &quote)
            .map(|(_, r)| r.clone())
            .collect();
        sort_fx_rates(&mut items);
        Ok(items)
    }

    fn fx_rates_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_fx_rates(&self, rates: &[FxRatePoint]) -> Result<()> {
        if rates.is_empty() {
            return Ok(());
        }
        let mut store = self.fx_rates.lock().await;
        for rate in rates {
            let normalized = FxRatePoint {
                base: rate.base.trim().to_uppercase(),
                quote: rate.quote.trim().to_uppercase(),
                ..rate.clone()
            };
            let key = (
                normalized.base.clone(),
                normalized.quote.clone(),
                normalized.as_of_date,
                normalized.kind,
            );
            if store
                .get(&key)
                .is_none_or(|existing| existing.timestamp <= normalized.timestamp)
            {
                store.insert(key, normalized);
            }
        }
        Ok(())
    }

    async fn get_asset_entry(&self, asset_id: &AssetId) -> Result<Option<AssetRegistryEntry>> {
        let assets = self.assets.lock().await;
        Ok(assets.get(asset_id).cloned())
    }

    async fn upsert_asset_entry(&self, entry: &AssetRegistryEntry) -> Result<()> {
        let mut assets = self.assets.lock().await;
        assets.insert(entry.id.clone(), entry.clone());
        Ok(())
    }
}

fn price_kind_rank(kind: PriceKind) -> u8 {
    match kind {
        PriceKind::Close => 0,
        PriceKind::AdjClose => 1,
        PriceKind::Quote => 2,
    }
}

fn fx_kind_rank(kind: FxRateKind) -> u8 {
    match kind {
        FxRateKind::Close => 0,
    }
}

pub(crate) fn compare_prices(a: &PricePoint, b: &PricePoint) -> std::cmp::Ordering {
    a.as_of_date
        .cmp(&b.as_of_date)
        .then_with(|| a.timestamp.cmp(&b.timestamp))
        .then_with(|| price_kind_rank(a.kind).cmp(&price_kind_rank(b.kind)))
        .then_with(|| a.quote_currency.cmp(&b.quote_currency))
        .then_with(|| a.source.cmp(&b.source))
        .then_with(|| a.price.cmp(&b.price))
        .then_with(|| a.asset_id.as_str().cmp(b.asset_id.as_str()))
}

pub(crate) fn sort_prices(items: &mut [PricePoint]) {
    items.sort_by(compare_prices);
}

pub(crate) fn compare_fx_rates(a: &FxRatePoint, b: &FxRatePoint) -> std::cmp::Ordering {
    a.as_of_date
        .cmp(&b.as_of_date)
        .then_with(|| a.timestamp.cmp(&b.timestamp))
        .then_with(|| fx_kind_rank(a.kind).cmp(&fx_kind_rank(b.kind)))
        .then_with(|| a.base.cmp(&b.base))
        .then_with(|| a.quote.cmp(&b.quote))
        .then_with(|| a.source.cmp(&b.source))
        .then_with(|| a.rate.cmp(&b.rate))
}

pub(crate) fn sort_fx_rates(items: &mut [FxRatePoint]) {
    items.sort_by(compare_fx_rates);
}
