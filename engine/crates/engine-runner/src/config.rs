use engine_core::{
    market::{Asset, Market},
    types::{AssetId, AssetSymbol, MarketId, Price, Quantity},
};

pub fn load() -> (Vec<Market>, Vec<Asset>) {
    let btc_id = AssetId(1);
    let usdt_id = AssetId(2);

    let btc = Asset {
        id: btc_id,
        symbol: AssetSymbol(String::from("BTC")),
        decimals: 8,
    };

    let usdt = Asset {
        id: usdt_id,
        symbol: AssetSymbol(String::from("USDT")),
        decimals: 6,
    };

    let btc_usdt = Market {
        id: MarketId(1),
        base_asset: btc_id,
        quote_asset: usdt_id,
        tick_size: Price(10_000),
        lot_size: Quantity(10_000),
        min_qty: Quantity(10_000),
        min_notional: 1_000_000,
    };

    (vec![btc_usdt], vec![btc, usdt])
}