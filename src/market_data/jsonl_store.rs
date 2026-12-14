use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use crate::storage::file_io;
use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use tokio::fs;

use super::store::{compare_fx_rates, compare_prices, sort_fx_rates, sort_prices};
use super::{
    AssetId, AssetRegistryEntry, FxRateKind, FxRatePoint, MarketDataStore, PriceKind, PricePoint,
};

#[derive(Clone)]
pub struct JsonlMarketDataStore {
    base_path: PathBuf,
    cache: Arc<Mutex<JsonlMarketDataCache>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FsCacheKey {
    len: u64,
    modified: Option<SystemTime>,
}

#[derive(Debug, Clone)]
struct CachedRead<T> {
    key: Option<FsCacheKey>,
    value: T,
}

#[derive(Debug, Clone)]
struct CachedCombined<T> {
    dir_key: Option<FsCacheKey>,
    file_keys: Vec<(PathBuf, Option<FsCacheKey>)>,
    value: Arc<Vec<T>>,
}

#[derive(Default)]
struct JsonlMarketDataCache {
    price_files: HashMap<PathBuf, CachedRead<Arc<Vec<PricePoint>>>>,
    price_dirs: HashMap<PathBuf, CachedRead<Vec<PathBuf>>>,
    all_prices: HashMap<AssetId, CachedCombined<PricePoint>>,
    fx_files: HashMap<PathBuf, CachedRead<Arc<Vec<FxRatePoint>>>>,
    fx_dirs: HashMap<PathBuf, CachedRead<Vec<PathBuf>>>,
    all_fx_rates: HashMap<(String, String), CachedCombined<FxRatePoint>>,
    asset_index: Option<CachedRead<Arc<HashMap<AssetId, AssetRegistryEntry>>>>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct MarketDataJsonlNormalizationStats {
    pub price_files_rewritten: usize,
    pub fx_files_rewritten: usize,
    pub price_points_sorted: usize,
    pub fx_rate_points_sorted: usize,
}

impl JsonlMarketDataStore {
    pub fn new(base_path: impl AsRef<Path>) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
            cache: Arc::new(Mutex::new(JsonlMarketDataCache::default())),
        }
    }

    fn assets_index_file(&self) -> PathBuf {
        self.base_path.join("assets").join("index.jsonl")
    }

    fn prices_dir(&self, asset_id: &AssetId) -> Result<PathBuf> {
        let value = asset_id.as_str();
        anyhow::ensure!(
            value.split('/').all(crate::models::Id::is_path_safe)
                && Path::new(value)
                    .components()
                    .all(|part| matches!(part, std::path::Component::Normal(_))),
            "Invalid asset id for storage: {value:?}"
        );
        Ok(self.base_path.join("prices").join(value))
    }

    fn fx_dir(&self, base: &str, quote: &str) -> PathBuf {
        let pair = format!("{}-{}", sanitize_code(base), sanitize_code(quote));
        self.base_path.join("fx").join(pair)
    }

    fn price_file(&self, asset_id: &AssetId, date: NaiveDate) -> Result<PathBuf> {
        Ok(self
            .prices_dir(asset_id)?
            .join(format!("{:04}.jsonl", date.year())))
    }

    fn fx_file(&self, base: &str, quote: &str, date: NaiveDate) -> PathBuf {
        self.fx_dir(base, quote)
            .join(format!("{:04}.jsonl", date.year()))
    }

    async fn fs_cache_key(path: &Path) -> Result<Option<FsCacheKey>> {
        match fs::metadata(path).await {
            Ok(metadata) => Ok(Some(FsCacheKey {
                len: metadata.len(),
                modified: metadata.modified().ok(),
            })),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("Failed to stat {}", path.display())),
        }
    }

    async fn read_jsonl<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        path: &Path,
    ) -> Result<Vec<T>> {
        file_io::read_jsonl(path).await
    }

    fn sort_prices(items: &mut [PricePoint]) {
        sort_prices(items);
    }

    fn sort_fx_rates(items: &mut [FxRatePoint]) {
        sort_fx_rates(items);
    }

    fn select_latest_price(
        &self,
        prices: &[PricePoint],
        date: NaiveDate,
        kind: PriceKind,
    ) -> Option<PricePoint> {
        let lo = prices.partition_point(|p| p.as_of_date < date);
        let hi = lo + prices[lo..].partition_point(|p| p.as_of_date == date);
        prices[lo..hi]
            .iter()
            .rev()
            .find(|p| p.kind == kind)
            .cloned()
    }

    fn select_latest_fx(
        &self,
        rates: &[FxRatePoint],
        date: NaiveDate,
        kind: FxRateKind,
    ) -> Option<FxRatePoint> {
        let lo = rates.partition_point(|r| r.as_of_date < date);
        let hi = lo + rates[lo..].partition_point(|r| r.as_of_date == date);
        rates[lo..hi].iter().rev().find(|r| r.kind == kind).cloned()
    }

    async fn read_cached_price_file(&self, path: &Path) -> Result<Arc<Vec<PricePoint>>> {
        let key = Self::fs_cache_key(path).await?;
        self.read_cached_price_file_with_key(path, key).await
    }

    async fn read_cached_price_file_with_key(
        &self,
        path: &Path,
        key: Option<FsCacheKey>,
    ) -> Result<Arc<Vec<PricePoint>>> {
        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            if let Some(cached) = cache.price_files.get(path) {
                if cached.key == key {
                    return Ok(Arc::clone(&cached.value));
                }
            }
        }

        let mut prices = self.read_jsonl::<PricePoint>(path).await?;
        Self::sort_prices(&mut prices);
        let value = Arc::new(prices);
        self.cache
            .lock()
            .expect("market data cache poisoned")
            .price_files
            .insert(
                path.to_path_buf(),
                CachedRead {
                    key,
                    value: Arc::clone(&value),
                },
            );
        Ok(value)
    }

    async fn read_cached_fx_file(&self, path: &Path) -> Result<Arc<Vec<FxRatePoint>>> {
        let key = Self::fs_cache_key(path).await?;
        self.read_cached_fx_file_with_key(path, key).await
    }

    async fn read_cached_fx_file_with_key(
        &self,
        path: &Path,
        key: Option<FsCacheKey>,
    ) -> Result<Arc<Vec<FxRatePoint>>> {
        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            if let Some(cached) = cache.fx_files.get(path) {
                if cached.key == key {
                    return Ok(Arc::clone(&cached.value));
                }
            }
        }

        let mut rates = self.read_jsonl::<FxRatePoint>(path).await?;
        Self::sort_fx_rates(&mut rates);
        let value = Arc::new(rates);
        self.cache
            .lock()
            .expect("market data cache poisoned")
            .fx_files
            .insert(
                path.to_path_buf(),
                CachedRead {
                    key,
                    value: Arc::clone(&value),
                },
            );
        Ok(value)
    }

    async fn list_cached_jsonl_files_with_key(
        &self,
        dir: &Path,
        is_fx: bool,
    ) -> Result<(Option<FsCacheKey>, Vec<PathBuf>)> {
        let key = Self::fs_cache_key(dir).await?;
        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            let cached = if is_fx {
                cache.fx_dirs.get(dir)
            } else {
                cache.price_dirs.get(dir)
            };
            if let Some(cached) = cached {
                if cached.key == key {
                    return Ok((key, cached.value.clone()));
                }
            }
        }

        let mut entries = match fs::read_dir(dir).await {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let value = Vec::new();
                let mut cache = self.cache.lock().expect("market data cache poisoned");
                let target = if is_fx {
                    &mut cache.fx_dirs
                } else {
                    &mut cache.price_dirs
                };
                target.insert(
                    dir.to_path_buf(),
                    CachedRead {
                        key: key.clone(),
                        value,
                    },
                );
                return Ok((key, Vec::new()));
            }
            Err(e) => return Err(e).context("Failed to read market data directory"),
        };

        let mut files = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                files.push(path);
            }
        }
        files.sort();

        let value = files.clone();
        let mut cache = self.cache.lock().expect("market data cache poisoned");
        let target = if is_fx {
            &mut cache.fx_dirs
        } else {
            &mut cache.price_dirs
        };
        target.insert(
            dir.to_path_buf(),
            CachedRead {
                key: key.clone(),
                value,
            },
        );
        Ok((key, files))
    }

    async fn read_cached_asset_index(&self) -> Result<Arc<HashMap<AssetId, AssetRegistryEntry>>> {
        let path = self.assets_index_file();
        let key = Self::fs_cache_key(&path).await?;
        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            if let Some(cached) = &cache.asset_index {
                if cached.key == key {
                    return Ok(Arc::clone(&cached.value));
                }
            }
        }

        let entries: Vec<AssetRegistryEntry> = self.read_jsonl(&path).await?;
        let mut by_id = HashMap::new();
        for entry in entries {
            by_id.insert(entry.id.clone(), entry);
        }

        let value = Arc::new(by_id);
        self.cache
            .lock()
            .expect("market data cache poisoned")
            .asset_index = Some(CachedRead {
            key,
            value: Arc::clone(&value),
        });
        Ok(value)
    }

    fn invalidate_price_dir(&self, asset_id: &AssetId) -> Result<()> {
        let dir = self.prices_dir(asset_id)?;
        let mut cache = self.cache.lock().expect("market data cache poisoned");
        cache.price_dirs.remove(&dir);
        cache.all_prices.remove(asset_id);
        Ok(())
    }

    fn invalidate_fx_dir(&self, base: &str, quote: &str) {
        let dir = self.fx_dir(base, quote);
        let pair_key = (sanitize_code(base), sanitize_code(quote));
        let mut cache = self.cache.lock().expect("market data cache poisoned");
        cache.fx_dirs.remove(&dir);
        cache.all_fx_rates.remove(&pair_key);
    }

    fn clear_cache(&self) {
        *self.cache.lock().expect("market data cache poisoned") = JsonlMarketDataCache::default();
    }
}

#[async_trait::async_trait]
impl MarketDataStore for JsonlMarketDataStore {
    async fn get_price(
        &self,
        asset_id: &AssetId,
        date: NaiveDate,
        kind: PriceKind,
    ) -> Result<Option<PricePoint>> {
        let path = self.price_file(asset_id, date)?;
        let prices = self.read_cached_price_file(&path).await?;
        Ok(self.select_latest_price(&prices, date, kind))
    }

    async fn get_all_prices(&self, asset_id: &AssetId) -> Result<Vec<PricePoint>> {
        Ok(self.all_prices_shared(asset_id).await?.as_ref().clone())
    }

    async fn all_prices_shared(&self, asset_id: &AssetId) -> Result<Arc<Vec<PricePoint>>> {
        let prices_dir = self.prices_dir(asset_id)?;
        let (dir_key, files) = self
            .list_cached_jsonl_files_with_key(&prices_dir, false)
            .await?;

        let mut file_keys = Vec::with_capacity(files.len());
        for path in &files {
            file_keys.push((path.clone(), Self::fs_cache_key(path).await?));
        }

        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            if let Some(cached) = cache.all_prices.get(asset_id) {
                if cached.dir_key == dir_key && cached.file_keys == file_keys {
                    return Ok(Arc::clone(&cached.value));
                }
            }
        }

        let combined = if file_keys.is_empty() {
            Arc::new(Vec::new())
        } else if file_keys.len() == 1 {
            self.read_cached_price_file_with_key(&file_keys[0].0, file_keys[0].1.clone())
                .await?
        } else {
            let mut chunks = Vec::with_capacity(file_keys.len());
            let mut total_len = 0usize;
            for (path, key) in &file_keys {
                let chunk = self
                    .read_cached_price_file_with_key(path, key.clone())
                    .await?;
                total_len += chunk.len();
                chunks.push(chunk);
            }
            let mut all_prices = Vec::with_capacity(total_len);
            let mut needs_sort = false;
            for chunk in &chunks {
                if let (Some(prev_last), Some(next_first)) = (all_prices.last(), chunk.first()) {
                    if compare_prices(prev_last, next_first).is_gt() {
                        needs_sort = true;
                    }
                }
                all_prices.extend_from_slice(chunk);
            }
            if needs_sort {
                Self::sort_prices(&mut all_prices);
            }
            Arc::new(all_prices)
        };

        self.cache
            .lock()
            .expect("market data cache poisoned")
            .all_prices
            .insert(
                asset_id.clone(),
                CachedCombined {
                    dir_key,
                    file_keys,
                    value: Arc::clone(&combined),
                },
            );
        Ok(combined)
    }

    fn prices_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_prices(&self, prices: &[PricePoint]) -> Result<()> {
        if prices.is_empty() {
            return Ok(());
        }

        let mut grouped: std::collections::HashMap<(String, i32), Vec<PricePoint>> =
            std::collections::HashMap::new();

        for price in prices {
            self.prices_dir(&price.asset_id)?;
            let key = (price.asset_id.to_string(), price.as_of_date.year());
            grouped.entry(key).or_default().push(price.clone());
        }

        for ((asset_id, year), items) in grouped {
            let date =
                NaiveDate::from_ymd_opt(year, 1, 1).context("Invalid price date for storage")?;
            let asset_id = AssetId::from(asset_id);
            let path = self.price_file(&asset_id, date)?;
            file_io::update_jsonl(&path, move |all_items: &mut Vec<PricePoint>| {
                all_items.extend(items);
                Self::sort_prices(all_items);
                Ok(((), true))
            })
            .await?;
            self.cache
                .lock()
                .expect("market data cache poisoned")
                .price_files
                .remove(&path);
            self.invalidate_price_dir(&asset_id)?;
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
        let path = self.fx_file(base, quote, date);
        let rates = self.read_cached_fx_file(&path).await?;
        Ok(self.select_latest_fx(&rates, date, kind))
    }

    async fn get_all_fx_rates(&self, base: &str, quote: &str) -> Result<Vec<FxRatePoint>> {
        Ok(self
            .all_fx_rates_shared(base, quote)
            .await?
            .as_ref()
            .clone())
    }

    async fn all_fx_rates_shared(&self, base: &str, quote: &str) -> Result<Arc<Vec<FxRatePoint>>> {
        let fx_dir = self.fx_dir(base, quote);
        let pair_key = (sanitize_code(base), sanitize_code(quote));
        let (dir_key, files) = self.list_cached_jsonl_files_with_key(&fx_dir, true).await?;

        let mut file_keys = Vec::with_capacity(files.len());
        for path in &files {
            file_keys.push((path.clone(), Self::fs_cache_key(path).await?));
        }

        {
            let cache = self.cache.lock().expect("market data cache poisoned");
            if let Some(cached) = cache.all_fx_rates.get(&pair_key) {
                if cached.dir_key == dir_key && cached.file_keys == file_keys {
                    return Ok(Arc::clone(&cached.value));
                }
            }
        }

        let combined = if file_keys.is_empty() {
            Arc::new(Vec::new())
        } else if file_keys.len() == 1 {
            self.read_cached_fx_file_with_key(&file_keys[0].0, file_keys[0].1.clone())
                .await?
        } else {
            let mut chunks = Vec::with_capacity(file_keys.len());
            let mut total_len = 0usize;
            for (path, key) in &file_keys {
                let chunk = self.read_cached_fx_file_with_key(path, key.clone()).await?;
                total_len += chunk.len();
                chunks.push(chunk);
            }
            let mut all_rates = Vec::with_capacity(total_len);
            let mut needs_sort = false;
            for chunk in &chunks {
                if let (Some(prev_last), Some(next_first)) = (all_rates.last(), chunk.first()) {
                    if compare_fx_rates(prev_last, next_first).is_gt() {
                        needs_sort = true;
                    }
                }
                all_rates.extend_from_slice(chunk);
            }
            if needs_sort {
                Self::sort_fx_rates(&mut all_rates);
            }
            Arc::new(all_rates)
        };

        self.cache
            .lock()
            .expect("market data cache poisoned")
            .all_fx_rates
            .insert(
                pair_key,
                CachedCombined {
                    dir_key,
                    file_keys,
                    value: Arc::clone(&combined),
                },
            );
        Ok(combined)
    }

    fn fx_rates_sorted_by_date(&self) -> bool {
        true
    }

    async fn put_fx_rates(&self, rates: &[FxRatePoint]) -> Result<()> {
        if rates.is_empty() {
            return Ok(());
        }

        let mut grouped: std::collections::HashMap<(String, String, i32), Vec<FxRatePoint>> =
            std::collections::HashMap::new();

        for rate in rates {
            let key = (
                rate.base.clone(),
                rate.quote.clone(),
                rate.as_of_date.year(),
            );
            grouped.entry(key).or_default().push(rate.clone());
        }

        for ((base, quote, year), items) in grouped {
            let date =
                NaiveDate::from_ymd_opt(year, 1, 1).context("Invalid FX date for storage")?;
            let path = self.fx_file(&base, &quote, date);
            file_io::update_jsonl(&path, move |all_items: &mut Vec<FxRatePoint>| {
                all_items.extend(items);
                Self::sort_fx_rates(all_items);
                Ok(((), true))
            })
            .await?;
            self.cache
                .lock()
                .expect("market data cache poisoned")
                .fx_files
                .remove(&path);
            self.invalidate_fx_dir(&base, &quote);
        }

        Ok(())
    }

    async fn get_asset_entry(&self, asset_id: &AssetId) -> Result<Option<AssetRegistryEntry>> {
        Ok(self.read_cached_asset_index().await?.get(asset_id).cloned())
    }

    async fn upsert_asset_entry(&self, entry: &AssetRegistryEntry) -> Result<()> {
        let path = self.assets_index_file();
        file_io::append_jsonl(&path, &[entry]).await?;
        self.cache
            .lock()
            .expect("market data cache poisoned")
            .asset_index = None;
        Ok(())
    }
}

impl JsonlMarketDataStore {
    async fn collect_jsonl_files(dir: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let mut dirs = vec![dir.to_path_buf()];

        while let Some(dir_path) = dirs.pop() {
            let mut entries = match fs::read_dir(&dir_path).await {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e).context("Failed to read directory"),
            };

            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                let file_type = entry.file_type().await?;
                if file_type.is_dir() {
                    dirs.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                    files.push(path);
                }
            }
        }

        Ok(files)
    }

    pub async fn recompact_all_jsonl(&self) -> Result<MarketDataJsonlNormalizationStats> {
        let mut stats = MarketDataJsonlNormalizationStats::default();

        for path in Self::collect_jsonl_files(&self.base_path.join("prices")).await? {
            stats.price_points_sorted +=
                file_io::update_jsonl(&path, |prices: &mut Vec<PricePoint>| {
                    Self::sort_prices(prices);
                    Ok((prices.len(), true))
                })
                .await?;
            stats.price_files_rewritten += 1;
        }

        for path in Self::collect_jsonl_files(&self.base_path.join("fx")).await? {
            stats.fx_rate_points_sorted +=
                file_io::update_jsonl(&path, |rates: &mut Vec<FxRatePoint>| {
                    Self::sort_fx_rates(rates);
                    Ok((rates.len(), true))
                })
                .await?;
            stats.fx_files_rewritten += 1;
        }

        self.clear_cache();
        Ok(stats)
    }
}

fn sanitize_code(value: &str) -> String {
    value
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .to_uppercase()
}

#[cfg(test)]
#[path = "../../tests/unit/market_data/jsonl_store_tests.rs"]
mod jsonl_store_tests;
