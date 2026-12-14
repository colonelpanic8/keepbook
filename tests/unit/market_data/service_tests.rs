use super::*;
use crate::clock::FixedClock;
use crate::market_data::{AssetId, EquityPriceRouter, EquityPriceSource};
use crate::market_data::{MemoryMarketDataStore, PriceKind, PricePoint};
use chrono::{TimeZone, Utc};
use std::sync::Arc;

struct FixedEquityQuoteSource {
    point: PricePoint,
}

#[async_trait::async_trait]
impl EquityPriceSource for FixedEquityQuoteSource {
    async fn fetch_close(
        &self,
        _asset: &Asset,
        _asset_id: &AssetId,
        _date: NaiveDate,
    ) -> Result<Option<PricePoint>> {
        Ok(None)
    }

    async fn fetch_quote(&self, _asset: &Asset, _asset_id: &AssetId) -> Result<Option<PricePoint>> {
        Ok(Some(self.point.clone()))
    }

    fn name(&self) -> &str {
        "fixed"
    }
}

fn make_quote(
    asset_id: &AssetId,
    as_of_date: NaiveDate,
    ts: chrono::DateTime<Utc>,
    px: &str,
) -> PricePoint {
    PricePoint {
        asset_id: asset_id.clone(),
        as_of_date,
        timestamp: ts,
        kind: PriceKind::Quote,
        price: px.to_string(),
        quote_currency: "USD".to_string(),
        source: "fixed".to_string(),
    }
}

fn make_close(
    asset_id: &AssetId,
    as_of_date: NaiveDate,
    ts: chrono::DateTime<Utc>,
    px: &str,
) -> PricePoint {
    PricePoint {
        asset_id: asset_id.clone(),
        as_of_date,
        timestamp: ts,
        kind: PriceKind::Close,
        price: px.to_string(),
        quote_currency: "USD".to_string(),
        source: "fixed".to_string(),
    }
}

fn make_fx_close(
    base: &str,
    quote: &str,
    as_of_date: NaiveDate,
    ts: chrono::DateTime<Utc>,
    rate: &str,
) -> FxRatePoint {
    FxRatePoint {
        base: base.to_string(),
        quote: quote.to_string(),
        as_of_date,
        timestamp: ts,
        rate: rate.to_string(),
        kind: FxRateKind::Close,
        source: "fixed".to_string(),
    }
}

#[tokio::test]
async fn price_latest_with_status_uses_fresh_cached_quote() -> Result<()> {
    let now = Utc.with_ymd_and_hms(2026, 2, 6, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(now));

    let store = Arc::new(MemoryMarketDataStore::default());
    let mut svc = MarketDataService::new(store.clone(), None)
        .with_quote_staleness(std::time::Duration::from_secs(3600))
        .with_clock(clock);

    let asset = Asset::Equity {
        ticker: "AAPL".to_string(),
        exchange: Some("NASDAQ".to_string()),
    };
    let asset_id = AssetId::from_asset(&asset.normalized());
    let today = now.date_naive();

    let cached = make_quote(&asset_id, today, now - chrono::Duration::minutes(30), "100");
    store.put_prices(std::slice::from_ref(&cached)).await?;

    // Router exists but should not be used due to fresh cache.
    let src_quote = make_quote(&asset_id, today, now, "200");
    let router = Arc::new(EquityPriceRouter::new(vec![Arc::new(
        FixedEquityQuoteSource { point: src_quote },
    )]));
    svc = svc.with_equity_router(router);

    let (p, fetched) = svc.price_latest_with_status(&asset, today).await?;
    assert!(!fetched);
    assert_eq!(p.price, "100");
    Ok(())
}

#[tokio::test]
async fn price_latest_with_status_fetches_when_cached_quote_is_stale() -> Result<()> {
    let now = Utc.with_ymd_and_hms(2026, 2, 6, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(now));

    let store = Arc::new(MemoryMarketDataStore::default());
    let mut svc = MarketDataService::new(store.clone(), None)
        .with_quote_staleness(std::time::Duration::from_secs(3600))
        .with_clock(clock);

    let asset = Asset::Equity {
        ticker: "AAPL".to_string(),
        exchange: Some("NASDAQ".to_string()),
    };
    let asset_id = AssetId::from_asset(&asset.normalized());
    let today = now.date_naive();

    let cached = make_quote(&asset_id, today, now - chrono::Duration::hours(2), "100");
    store.put_prices(std::slice::from_ref(&cached)).await?;

    let src_quote = make_quote(&asset_id, today, now, "200");
    let router = Arc::new(EquityPriceRouter::new(vec![Arc::new(
        FixedEquityQuoteSource {
            point: src_quote.clone(),
        },
    )]));
    svc = svc.with_equity_router(router);

    let (p, fetched) = svc.price_latest_with_status(&asset, today).await?;
    assert!(fetched);
    assert_eq!(p.price, "200");
    Ok(())
}

#[tokio::test]
async fn price_latest_with_status_uses_stale_quote_before_older_close_when_fetch_unavailable(
) -> Result<()> {
    let now = Utc.with_ymd_and_hms(2026, 2, 7, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(now));

    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None)
        .with_quote_staleness(std::time::Duration::from_secs(3600))
        .with_clock(clock);

    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let today = now.date_naive();

    let older_close = make_close(
        &asset_id,
        today - chrono::Duration::days(4),
        now - chrono::Duration::days(4),
        "100",
    );
    let stale_quote = make_quote(&asset_id, today, now - chrono::Duration::hours(2), "120");
    store.put_prices(&[older_close, stale_quote]).await?;

    let (p, fetched) = svc.price_latest_with_status(&asset, today).await?;
    assert!(!fetched);
    assert_eq!(p.kind, PriceKind::Quote);
    assert_eq!(p.as_of_date, today);
    assert_eq!(p.price, "120");
    Ok(())
}

#[tokio::test]
async fn price_latest_force_ignores_fresh_cached_quote() -> Result<()> {
    let now = Utc.with_ymd_and_hms(2026, 2, 6, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(now));

    let store = Arc::new(MemoryMarketDataStore::default());
    let mut svc = MarketDataService::new(store.clone(), None)
        .with_quote_staleness(std::time::Duration::from_secs(3600))
        .with_clock(clock);

    let asset = Asset::Equity {
        ticker: "AAPL".to_string(),
        exchange: Some("NASDAQ".to_string()),
    };
    let asset_id = AssetId::from_asset(&asset.normalized());
    let today = now.date_naive();

    let cached = make_quote(&asset_id, today, now - chrono::Duration::minutes(5), "100");
    store.put_prices(std::slice::from_ref(&cached)).await?;

    let src_quote = make_quote(&asset_id, today, now, "200");
    let router = Arc::new(EquityPriceRouter::new(vec![Arc::new(
        FixedEquityQuoteSource {
            point: src_quote.clone(),
        },
    )]));
    svc = svc.with_equity_router(router);

    let (p, fetched) = svc.price_latest_force(&asset, today).await?;
    assert!(fetched);
    assert_eq!(p.price, "200");
    Ok(())
}

#[tokio::test]
async fn price_from_store_is_unbounded_by_default() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None);
    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_prices(std::slice::from_ref(&make_close(
            &asset_id,
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            Utc.with_ymd_and_hms(2024, 1, 1, 23, 59, 59).unwrap(),
            "100",
        )))
        .await?;

    let found = svc.price_from_store(&asset, query_date).await?;
    assert!(found.is_some());
    assert_eq!(
        found.unwrap().as_of_date,
        NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn with_lookback_days_bounds_store_lookup() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None).with_lookback_days(7);
    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_prices(std::slice::from_ref(&make_close(
            &asset_id,
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            Utc.with_ymd_and_hms(2024, 1, 1, 23, 59, 59).unwrap(),
            "100",
        )))
        .await?;

    let found = svc.price_from_store(&asset, query_date).await?;
    assert!(found.is_none());
    Ok(())
}

#[tokio::test]
async fn future_projection_uses_earliest_later_price_when_bounded_lookback_misses() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None)
        .with_lookback_days(7)
        .with_future_projection(true);
    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_prices(&[
            make_close(
                &asset_id,
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                Utc.with_ymd_and_hms(2024, 1, 1, 23, 59, 59).unwrap(),
                "100",
            ),
            make_close(
                &asset_id,
                NaiveDate::from_ymd_opt(2024, 1, 20).unwrap(),
                Utc.with_ymd_and_hms(2024, 1, 20, 23, 59, 59).unwrap(),
                "110",
            ),
        ])
        .await?;

    let found = svc.price_from_store(&asset, query_date).await?;
    assert!(found.is_some());
    assert_eq!(
        found.unwrap().as_of_date,
        NaiveDate::from_ymd_opt(2024, 1, 20).unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn valuation_price_from_store_prefers_same_day_quote_over_older_close() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None);
    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_prices(&[
            make_close(
                &asset_id,
                NaiveDate::from_ymd_opt(2024, 1, 14).unwrap(),
                Utc.with_ymd_and_hms(2024, 1, 14, 23, 59, 59).unwrap(),
                "100",
            ),
            make_quote(
                &asset_id,
                query_date,
                Utc.with_ymd_and_hms(2024, 1, 15, 12, 0, 0).unwrap(),
                "110",
            ),
        ])
        .await?;

    let found = svc.valuation_price_from_store(&asset, query_date).await?;
    assert!(found.is_some());
    let found = found.unwrap();
    assert_eq!(found.kind, PriceKind::Quote);
    assert_eq!(found.as_of_date, query_date);
    assert_eq!(found.price, "110");
    Ok(())
}

#[tokio::test]
async fn fx_from_store_is_unbounded_by_default() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_fx_rates(std::slice::from_ref(&make_fx_close(
            "USD",
            "EUR",
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            Utc.with_ymd_and_hms(2024, 1, 1, 23, 59, 59).unwrap(),
            "0.91",
        )))
        .await?;

    let found = svc.fx_from_store("USD", "EUR", query_date).await?;
    assert!(found.is_some());
    assert_eq!(
        found.unwrap().as_of_date,
        NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn future_projection_uses_earliest_later_fx_rate_when_bounded_lookback_misses() -> Result<()>
{
    let store = Arc::new(MemoryMarketDataStore::default());
    let svc = MarketDataService::new(store.clone(), None)
        .with_lookback_days(7)
        .with_future_projection(true);
    let query_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

    store
        .put_fx_rates(&[
            make_fx_close(
                "USD",
                "EUR",
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                Utc.with_ymd_and_hms(2024, 1, 1, 23, 59, 59).unwrap(),
                "0.91",
            ),
            make_fx_close(
                "USD",
                "EUR",
                NaiveDate::from_ymd_opt(2024, 1, 20).unwrap(),
                Utc.with_ymd_and_hms(2024, 1, 20, 23, 59, 59).unwrap(),
                "0.93",
            ),
        ])
        .await?;

    let found = svc.fx_from_store("USD", "EUR", query_date).await?;
    assert!(found.is_some());
    assert_eq!(
        found.unwrap().as_of_date,
        NaiveDate::from_ymd_opt(2024, 1, 20).unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn a_cutoff_falls_back_to_the_closest_reading_when_nothing_was_recorded_by_then() -> Result<()>
{
    let store = Arc::new(MemoryMarketDataStore::new());
    let asset = Asset::equity("AAPL");
    let date = NaiveDate::from_ymd_opt(2026, 2, 2).unwrap();
    // The only close for this date was written down at the end of it, which is
    // the normal case for daily prices.
    store
        .put_prices(&[PricePoint {
            asset_id: AssetId::from_asset(&asset),
            as_of_date: date,
            timestamp: Utc.with_ymd_and_hms(2026, 2, 2, 23, 0, 0).unwrap(),
            price: "100".to_string(),
            quote_currency: "USD".to_string(),
            kind: PriceKind::Close,
            source: "test".to_string(),
        }])
        .await?;

    let service = MarketDataService::new(store, None);
    let cutoff = Utc.with_ymd_and_hms(2026, 2, 2, 9, 0, 0).unwrap();
    let price = service
        .price_from_store_at(&asset, date, Some(cutoff))
        .await?
        .expect("a date's only reading still values that date");
    assert_eq!(price.price, "100");
    Ok(())
}

#[tokio::test]
async fn a_cutoff_prefers_a_same_day_reading_recorded_by_then() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::new());
    let asset = Asset::equity("AAPL");
    let date = NaiveDate::from_ymd_opt(2026, 2, 2).unwrap();
    let price = |timestamp, value: &str, kind| PricePoint {
        asset_id: AssetId::from_asset(&asset),
        as_of_date: date,
        timestamp,
        price: value.to_string(),
        quote_currency: "USD".to_string(),
        kind,
        source: "test".to_string(),
    };
    // A quote taken in the morning and the day's close written down after the
    // market closed.
    let morning = Utc.with_ymd_and_hms(2026, 2, 2, 9, 0, 0).unwrap();
    let evening = Utc.with_ymd_and_hms(2026, 2, 2, 21, 0, 0).unwrap();
    store
        .put_prices(&[
            price(morning, "100", PriceKind::Quote),
            price(evening, "110", PriceKind::Close),
        ])
        .await?;

    let service = MarketDataService::new(store, None);
    let at = |hour| Some(Utc.with_ymd_and_hms(2026, 2, 2, hour, 0, 0).unwrap());
    let price_at = |cutoff| {
        let service = &service;
        let asset = &asset;
        async move {
            service
                .price_from_store_at(asset, date, cutoff)
                .await
                .map(|price| price.expect("a reading exists").price)
        }
    };

    assert_eq!(
        price_at(at(12)).await?,
        "100",
        "noon only knows the morning reading"
    );
    assert_eq!(price_at(at(22)).await?, "110");
    assert_eq!(
        price_at(None).await?,
        "110",
        "a date query takes the newest reading"
    );
    Ok(())
}

#[tokio::test]
async fn a_cutoff_does_not_hide_a_later_recorded_close_behind_an_older_reading() -> Result<()> {
    let store = Arc::new(MemoryMarketDataStore::new());
    let asset = Asset::equity("AAPL");
    let price = |as_of_date, timestamp, value: &str| PricePoint {
        asset_id: AssetId::from_asset(&asset),
        as_of_date,
        timestamp,
        price: value.to_string(),
        quote_currency: "USD".to_string(),
        kind: PriceKind::Close,
        source: "test".to_string(),
    };
    // A price written down during a sync weeks ago, then the point's own close
    // backfilled after the point's instant. Only the recording time is known,
    // and it says nothing about when the close was true.
    let sync_day = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 2, 2).unwrap();
    store
        .put_prices(&[
            price(
                sync_day,
                sync_day.and_hms_opt(12, 0, 0).unwrap().and_utc(),
                "90",
            ),
            price(
                date,
                Utc.with_ymd_and_hms(2026, 2, 10, 0, 0, 0).unwrap(),
                "100",
            ),
        ])
        .await?;

    let service = MarketDataService::new(store, None);
    let cutoff = Utc.with_ymd_and_hms(2026, 2, 2, 9, 0, 0).unwrap();
    let selected = service
        .price_from_store_at(&asset, date, Some(cutoff))
        .await?
        .expect("a reading exists");
    assert_eq!(
        selected.price, "100",
        "the date's own close beats a stale earlier reading"
    );
    Ok(())
}

#[test]
fn sorted_price_selectors_match_linear_scan_across_edge_cases() {
    let asset = Asset::equity("AAPL");
    let asset_id = AssetId::from_asset(&asset);
    let d = |day| NaiveDate::from_ymd_opt(2026, 2, day).unwrap();
    let ts = |day, hour| Utc.with_ymd_and_hms(2026, 2, day, hour, 0, 0).unwrap();

    let mut prices = vec![
        make_close(&asset_id, d(1), ts(1, 21), "100"),
        make_quote(&asset_id, d(2), ts(2, 9), "101"),
        make_close(&asset_id, d(2), ts(2, 9), "102"), // timestamp tie on same day
        make_close(&asset_id, d(2), ts(2, 21), "103"),
        make_close(&asset_id, d(4), ts(5, 10), "104"), // backfilled next day
        make_quote(&asset_id, d(4), ts(4, 15), "105"),
        make_close(&asset_id, d(7), ts(7, 21), "107"),
    ];
    crate::market_data::store::sort_prices(&mut prices);

    let dates = [d(1), d(2), d(3), d(4), d(5), d(7), d(8)];
    let cutoffs = [
        None,
        Some(ts(1, 10)),
        Some(ts(2, 8)),
        Some(ts(2, 9)),
        Some(ts(2, 12)),
        Some(ts(2, 22)),
        Some(ts(4, 14)),
        Some(ts(4, 16)),
        Some(ts(6, 12)),
    ];

    let price_key =
        |p: Option<PricePoint>| p.map(|p| (p.as_of_date, p.timestamp, p.price, p.kind, p.source));

    for &date in &dates {
        assert_eq!(
            price_key(select_latest_price_on_date(&prices, date, true)),
            price_key(select_latest_price_on_date(&prices, date, false)),
            "on_date mismatch for {date}"
        );
        assert_eq!(
            price_key(select_earliest_price_on_or_after(&prices, date, true)),
            price_key(select_earliest_price_on_or_after(&prices, date, false)),
            "earliest_on_or_after mismatch for {date}"
        );
        for &cutoff in &cutoffs {
            assert_eq!(
                price_key(select_latest_price_on_or_before(
                    &prices, date, cutoff, true
                )),
                price_key(select_latest_price_on_or_before(
                    &prices, date, cutoff, false
                )),
                "on_or_before mismatch for {date} cutoff={cutoff:?}"
            );
            for &start in &dates {
                assert_eq!(
                    price_key(select_latest_price_in_range(
                        &prices, start, date, cutoff, true
                    )),
                    price_key(select_latest_price_in_range(
                        &prices, start, date, cutoff, false
                    )),
                    "in_range mismatch for {start}..={date} cutoff={cutoff:?}"
                );
            }
        }
    }
}

#[test]
fn sorted_fx_selectors_match_linear_scan_across_edge_cases() {
    let d = |day| NaiveDate::from_ymd_opt(2026, 2, day).unwrap();
    let ts = |day, hour| Utc.with_ymd_and_hms(2026, 2, day, hour, 0, 0).unwrap();

    let mut rates = vec![
        make_fx_close("USD", "EUR", d(1), ts(1, 18), "0.90"),
        make_fx_close("USD", "EUR", d(2), ts(2, 9), "0.91"),
        make_fx_close("USD", "EUR", d(2), ts(2, 9), "0.915"), // tie
        make_fx_close("USD", "EUR", d(2), ts(2, 20), "0.92"),
        make_fx_close("USD", "EUR", d(5), ts(6, 12), "0.95"),
    ];
    crate::market_data::store::sort_fx_rates(&mut rates);

    let dates = [d(1), d(2), d(3), d(5), d(6)];
    let cutoffs = [
        None,
        Some(ts(2, 8)),
        Some(ts(2, 9)),
        Some(ts(2, 12)),
        Some(ts(5, 10)),
    ];
    let fx_key =
        |r: Option<FxRatePoint>| r.map(|r| (r.as_of_date, r.timestamp, r.rate, r.kind, r.source));

    for &date in &dates {
        assert_eq!(
            fx_key(select_earliest_fx_rate_on_or_after(&rates, date, true)),
            fx_key(select_earliest_fx_rate_on_or_after(&rates, date, false)),
            "earliest fx mismatch for {date}"
        );
        for &cutoff in &cutoffs {
            assert_eq!(
                fx_key(select_latest_fx_rate_on_or_before(
                    &rates, date, cutoff, true
                )),
                fx_key(select_latest_fx_rate_on_or_before(
                    &rates, date, cutoff, false
                )),
                "fx on_or_before mismatch for {date} cutoff={cutoff:?}"
            );
            for &start in &dates {
                assert_eq!(
                    fx_key(select_latest_fx_rate_in_range(
                        &rates, start, date, cutoff, true
                    )),
                    fx_key(select_latest_fx_rate_in_range(
                        &rates, start, date, cutoff, false
                    )),
                    "fx in_range mismatch for {start}..={date} cutoff={cutoff:?}"
                );
            }
        }
    }
}
