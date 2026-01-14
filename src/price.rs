use alloy::transports::http::reqwest;
use std::time::Duration;
use serde_json::Value;

pub async fn fetch_price(symbol: &str) -> anyhow::Result<f32> {
    let url = format!(
        "https://api.binance.com/api/v3/ticker/price?symbol={}",
        symbol.to_uppercase()
    );
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    let resp = client.get(&url).send().await?;
    let resp_json: Value = resp.json().await?;
    let price_str = resp_json["price"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Price not found in response"))?;
    let price: f32 = price_str.parse()?;

    Ok(price)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn test_fetch_price() {
        let price = fetch_price("BTCUSDT").await.unwrap();
        println!("BTCUSDT price: {}", price);
        assert!(price > 0.0);
    }
}
