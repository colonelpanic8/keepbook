use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

/// Represents an asset type with type-specific identification fields.
/// The `asset_type` field determines what other fields are present.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Asset {
    Currency {
        iso_code: String,
    },
    ManualValue {
        name: String,
        currency: String,
    },
    Equity {
        ticker: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        exchange: Option<String>,
    },
    Crypto {
        symbol: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        network: Option<String>,
    },
    /// One side of a Kalshi market, priced per contract.
    Kalshi {
        ticker: String,
        side: ContractSide,
        /// Display name only; not part of the asset's identity.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// One side of a Polymarket US market. The exchange records a NO position as a short of
    /// the market's single instrument; it is stored here as the NO contract it is economically.
    PolymarketUs {
        slug: String,
        side: ContractSide,
        /// Display name only; not part of the asset's identity.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}

/// The side of a binary event contract; YES and NO contracts are priced separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractSide {
    Yes,
    No,
}

impl ContractSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Yes => "Yes",
            Self::No => "No",
        }
    }
}

impl Asset {
    pub fn currency(iso_code: impl Into<String>) -> Self {
        let iso_code = iso_code.into();
        Asset::Currency {
            iso_code: iso_code.trim().to_string(),
        }
    }

    pub fn crypto(symbol: impl Into<String>) -> Self {
        let symbol = symbol.into();
        Asset::Crypto {
            symbol: symbol.trim().to_string(),
            network: None,
        }
    }

    pub fn equity(ticker: impl Into<String>) -> Self {
        let ticker = ticker.into();
        Asset::Equity {
            ticker: ticker.trim().to_string(),
            exchange: None,
        }
    }

    pub fn manual_value(name: impl Into<String>, currency: impl Into<String>) -> Self {
        let name = name.into();
        let currency = currency.into();
        Asset::ManualValue {
            name: name.trim().to_string(),
            currency: currency.trim().to_string(),
        }
    }

    pub fn kalshi(ticker: impl Into<String>, side: ContractSide, name: Option<String>) -> Self {
        Asset::Kalshi {
            ticker: ticker.into().trim().to_string(),
            side,
            name: normalize_opt_name(&name),
        }
    }

    pub fn polymarket_us(
        slug: impl Into<String>,
        side: ContractSide,
        name: Option<String>,
    ) -> Self {
        Asset::PolymarketUs {
            slug: slug.into().trim().to_string(),
            side,
            name: normalize_opt_name(&name),
        }
    }

    pub fn normalized(&self) -> Self {
        match self {
            Asset::Currency { iso_code } => Asset::Currency {
                iso_code: normalize_currency_code(iso_code),
            },
            Asset::ManualValue { name, currency } => Asset::ManualValue {
                name: normalize_name(name),
                currency: normalize_currency_code(currency),
            },
            Asset::Equity { ticker, exchange } => Asset::Equity {
                ticker: normalize_upper(ticker),
                exchange: normalize_opt_upper(exchange),
            },
            Asset::Crypto { symbol, network } => Asset::Crypto {
                symbol: normalize_upper(symbol),
                network: normalize_opt_lower(network),
            },
            Asset::Kalshi { ticker, side, name } => Asset::Kalshi {
                ticker: normalize_upper(ticker),
                side: *side,
                name: normalize_opt_name(name),
            },
            Asset::PolymarketUs { slug, side, name } => Asset::PolymarketUs {
                slug: normalize_lower(slug),
                side: *side,
                name: normalize_opt_name(name),
            },
        }
    }
}

fn normalize_currency_code(value: &str) -> String {
    let trimmed = value.trim();
    // Some sources provide ISO 4217 numeric codes (e.g. "840" for USD).
    // Normalize those into alpha codes where we can.
    match trimmed {
        "840" => "USD".to_string(),
        _ => trimmed.to_uppercase(),
    }
}

fn currency_code_str(value: &str) -> &str {
    match value.trim() {
        "840" => "USD",
        other => other,
    }
}

fn trimmed_non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

fn eq_trimmed_upper(a: &str, b: &str) -> bool {
    let a = a.trim();
    let b = b.trim();
    if a.is_ascii() && b.is_ascii() {
        a.eq_ignore_ascii_case(b)
    } else {
        a.chars()
            .flat_map(char::to_uppercase)
            .eq(b.chars().flat_map(char::to_uppercase))
    }
}

fn eq_trimmed_lower(a: &str, b: &str) -> bool {
    let a = a.trim();
    let b = b.trim();
    if a.is_ascii() && b.is_ascii() {
        a.eq_ignore_ascii_case(b)
    } else {
        a.chars()
            .flat_map(char::to_lowercase)
            .eq(b.chars().flat_map(char::to_lowercase))
    }
}

fn eq_opt_trimmed_upper(a: &Option<String>, b: &Option<String>) -> bool {
    match (trimmed_non_empty(a), trimmed_non_empty(b)) {
        (Some(a), Some(b)) => eq_trimmed_upper(a, b),
        (None, None) => true,
        _ => false,
    }
}

fn eq_opt_trimmed_lower(a: &Option<String>, b: &Option<String>) -> bool {
    match (trimmed_non_empty(a), trimmed_non_empty(b)) {
        (Some(a), Some(b)) => eq_trimmed_lower(a, b),
        (None, None) => true,
        _ => false,
    }
}

struct StackHashBuf<'a, H: Hasher> {
    state: &'a mut H,
    buf: [u8; 64],
    len: usize,
}

impl<'a, H: Hasher> StackHashBuf<'a, H> {
    fn new(state: &'a mut H) -> Self {
        Self {
            state,
            buf: [0; 64],
            len: 0,
        }
    }

    #[inline]
    fn push_bytes(&mut self, bytes: &[u8]) {
        if self.len + bytes.len() > self.buf.len() {
            self.flush();
        }
        if bytes.len() > self.buf.len() {
            self.state.write(bytes);
        } else {
            self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
            self.len += bytes.len();
        }
    }

    #[inline]
    fn flush(&mut self) {
        if self.len > 0 {
            self.state.write(&self.buf[..self.len]);
            self.len = 0;
        }
    }
}

impl<H: Hasher> Drop for StackHashBuf<'_, H> {
    fn drop(&mut self) {
        self.flush();
    }
}

fn hash_trimmed_upper<H: Hasher>(value: &str, state: &mut H) {
    let trimmed = value.trim();
    let mut writer = StackHashBuf::new(state);
    if trimmed.is_ascii() {
        for &b in trimmed.as_bytes() {
            writer.push_bytes(&[b.to_ascii_uppercase()]);
        }
    } else {
        let mut char_buf = [0u8; 4];
        for ch in trimmed.chars().flat_map(char::to_uppercase) {
            writer.push_bytes(ch.encode_utf8(&mut char_buf).as_bytes());
        }
    }
    writer.push_bytes(&[0xff]);
}

fn hash_trimmed_lower<H: Hasher>(value: &str, state: &mut H) {
    let trimmed = value.trim();
    let mut writer = StackHashBuf::new(state);
    if trimmed.is_ascii() {
        for &b in trimmed.as_bytes() {
            writer.push_bytes(&[b.to_ascii_lowercase()]);
        }
    } else {
        let mut char_buf = [0u8; 4];
        for ch in trimmed.chars().flat_map(char::to_lowercase) {
            writer.push_bytes(ch.encode_utf8(&mut char_buf).as_bytes());
        }
    }
    writer.push_bytes(&[0xff]);
}

fn hash_opt_trimmed_upper<H: Hasher>(value: &Option<String>, state: &mut H) {
    match trimmed_non_empty(value) {
        Some(v) => {
            state.write_u8(1);
            hash_trimmed_upper(v, state);
        }
        None => state.write_u8(0),
    }
}

fn hash_opt_trimmed_lower<H: Hasher>(value: &Option<String>, state: &mut H) {
    match trimmed_non_empty(value) {
        Some(v) => {
            state.write_u8(1);
            hash_trimmed_lower(v, state);
        }
        None => state.write_u8(0),
    }
}

fn normalize_upper(value: &str) -> String {
    value.trim().to_uppercase()
}

fn normalize_lower(value: &str) -> String {
    value.trim().to_lowercase()
}

fn normalize_name(value: &str) -> String {
    value.trim().to_string()
}

fn normalize_opt_name(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(normalize_name)
        .filter(|v| !v.is_empty())
}

fn normalize_opt_upper(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.to_uppercase())
}

fn normalize_opt_lower(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.to_lowercase())
}

impl PartialEq for Asset {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Asset::Currency { iso_code: a }, Asset::Currency { iso_code: b }) => {
                eq_trimmed_upper(currency_code_str(a), currency_code_str(b))
            }
            (
                Asset::ManualValue {
                    name: name_a,
                    currency: currency_a,
                },
                Asset::ManualValue {
                    name: name_b,
                    currency: currency_b,
                },
            ) => {
                eq_trimmed_lower(name_a, name_b)
                    && eq_trimmed_upper(
                        currency_code_str(currency_a),
                        currency_code_str(currency_b),
                    )
            }
            (
                Asset::Equity {
                    ticker: a,
                    exchange: ex_a,
                },
                Asset::Equity {
                    ticker: b,
                    exchange: ex_b,
                },
            ) => eq_trimmed_upper(a, b) && eq_opt_trimmed_upper(ex_a, ex_b),
            (
                Asset::Crypto {
                    symbol: a,
                    network: net_a,
                },
                Asset::Crypto {
                    symbol: b,
                    network: net_b,
                },
            ) => eq_trimmed_upper(a, b) && eq_opt_trimmed_lower(net_a, net_b),
            (
                Asset::Kalshi {
                    ticker: a,
                    side: side_a,
                    ..
                },
                Asset::Kalshi {
                    ticker: b,
                    side: side_b,
                    ..
                },
            ) => side_a == side_b && eq_trimmed_upper(a, b),
            (
                Asset::PolymarketUs {
                    slug: a,
                    side: side_a,
                    ..
                },
                Asset::PolymarketUs {
                    slug: b,
                    side: side_b,
                    ..
                },
            ) => side_a == side_b && eq_trimmed_lower(a, b),
            _ => false,
        }
    }
}

impl Eq for Asset {}

impl Hash for Asset {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Asset::Currency { iso_code } => {
                state.write_u8(0);
                hash_trimmed_upper(currency_code_str(iso_code), state);
            }
            Asset::ManualValue { name, currency } => {
                state.write_u8(1);
                hash_trimmed_lower(name, state);
                hash_trimmed_upper(currency_code_str(currency), state);
            }
            Asset::Equity { ticker, exchange } => {
                state.write_u8(2);
                hash_trimmed_upper(ticker, state);
                hash_opt_trimmed_upper(exchange, state);
            }
            Asset::Crypto { symbol, network } => {
                state.write_u8(3);
                hash_trimmed_upper(symbol, state);
                hash_opt_trimmed_lower(network, state);
            }
            Asset::Kalshi { ticker, side, .. } => {
                state.write_u8(4);
                hash_trimmed_upper(ticker, state);
                side.hash(state);
            }
            Asset::PolymarketUs { slug, side, .. } => {
                state.write_u8(5);
                hash_trimmed_lower(slug, state);
                side.hash(state);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/models/asset_tests.rs"]
mod asset_tests;
