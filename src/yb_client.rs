mod contracts;
mod pool;
mod token;

use crate::config::{AlertOnlyConfig, DepositInfoConfig, PriceOracleConfig};
use crate::math::{adjust_decimals, calc_available_debt, calc_available_deposit, pow10_u256};
use crate::price::fetch_price;
use alloy::network::{Ethereum, TransactionBuilder};
use alloy::primitives::utils::{format_ether, format_units, parse_ether, parse_units};
use alloy::primitives::{Address, Bytes, U256};
use alloy::providers::{DynProvider, Provider, ProviderBuilder};
use alloy::rpc::types::TransactionRequest;
use alloy::signers::local::PrivateKeySigner;
use pool::Pool;
use std::cmp::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Notify};
use tokio::time::sleep;
use tokio_stream::StreamExt;
use tracing::{debug, error};

const BPS_MAX: u32 = 10_000;

pub struct YbClient {
    pub pool: Pool<DynProvider<Ethereum>>,
    user: Address,
    provider: DynProvider<Ethereum>,
    deposit_info_cfg: DepositInfoConfig,
    price_oracle_cfg: PriceOracleConfig,
    alert_only_config: Option<AlertOnlyConfig>,
    price: Mutex<f32>,
}

pub struct DepositAmounts {
    pub assets: U256,
    pub debt: U256,
}

impl YbClient {
    pub async fn build(
        signer: PrivateKeySigner,
        rpc_url: &str,
        deposit_info_cfg: DepositInfoConfig,
        price_oracle_cfg: PriceOracleConfig,
        alert_only_config: Option<AlertOnlyConfig>,
    ) -> anyhow::Result<YbClient> {
        let user = signer.address();
        let provider = ProviderBuilder::new()
            .wallet(signer)
            .connect(rpc_url)
            .await?
            .erased();
        let pool = Pool::load(deposit_info_cfg.pool_address, provider.clone()).await?;
        let price = fetch_price(&price_oracle_cfg.symbol).await?;

        Ok(YbClient {
            pool,
            user,
            provider,
            deposit_info_cfg,
            price_oracle_cfg,
            alert_only_config,
            price: Mutex::new(price),
        })
    }

    pub async fn get_updates_notification(self: &Arc<Self>) -> Arc<Notify> {
        let notify = Arc::new(Notify::new());
        self.logs_notification(Arc::clone(&notify)).await;
        self.price_updates_notification(Arc::clone(&notify)).await;

        notify
    }

    pub async fn compute_deposit_amounts(&self) -> anyhow::Result<DepositAmounts> {
        let deposit_data = self.pool.fetch_deposit_data(self.user).await?;
        debug!("{:?}", deposit_data);

        let available_debt = calc_available_debt(deposit_data.debt, deposit_data.value_oracle)?;
        debug!("Available debt: {}", format_ether(available_debt));

        if deposit_data.price_oracle.is_zero() {
            return Err(anyhow::anyhow!("Price oracle returned zero"));
        }

        let available_asset = calc_available_deposit(available_debt, deposit_data.price_oracle)?;
        debug!("Available asset: {}", format_ether(available_asset));

        // compute min deposit in asset units
        let min_deposit_tokens = if let Some(cfg) = &self.alert_only_config {
            &cfg.min_deposit_tokens
        } else {
            &self.deposit_info_cfg.min_deposit_tokens
        };
        let min_deposit_asset = parse_units(min_deposit_tokens, 18)?.get_absolute();

        if available_asset.cmp(&min_deposit_asset) == Ordering::Less {
            return Err(anyhow::anyhow!(
                "Available asset ({}) less than minimum deposit amount ({})",
                format_ether(available_asset),
                format_ether(min_deposit_asset)
            ));
        }

        if self.alert_only_config.is_some() {
            return Ok(DepositAmounts {
                assets: adjust_decimals(available_asset, 18, self.pool.asset.decimals)
                    .unwrap_or(U256::ZERO),
                debt: available_debt,
            });
        }

        // decide deposit amount limited by user balance
        let user_balance_adjusted =
            adjust_decimals(deposit_data.user_balance, self.pool.asset.decimals, 18)
                .unwrap_or(U256::ZERO);
        let dep = if available_asset <= user_balance_adjusted {
            available_asset
        } else {
            deposit_data.user_balance
        };

        let debt = dep
            .checked_mul(deposit_data.price_oracle)
            .ok_or_else(|| anyhow::anyhow!("Multiplication overflow"))?
            / pow10_u256(18);

        debug!(
            "Computed deposit amounts - assets: {}, debt: {}",
            format_ether(dep),
            format_ether(debt)
        );

        Ok(DepositAmounts {
            assets: adjust_decimals(dep, 18, self.pool.asset.decimals).unwrap_or(U256::ZERO),
            debt,
        })
    }

    pub async fn deposit(&self, deposit_amounts: DepositAmounts) -> anyhow::Result<String> {
        let shares = self
            .pool
            .preview_deposit(deposit_amounts.assets, deposit_amounts.debt, true)
            .call()
            .await?;

        // apply slippage
        let min_shares = shares
            .checked_mul(U256::from(
                BPS_MAX - self.deposit_info_cfg.shares_slippage_bps,
            ))
            .ok_or_else(|| anyhow::anyhow!("Multiplication overflow"))?
            / U256::from(BPS_MAX);

        let data = self
            .pool
            .deposit(deposit_amounts.assets, deposit_amounts.debt, min_shares)
            .calldata()
            .clone();

        let fee_cap = {
            // fee_usd = debt * fee_deposit_bps / BPS_MAX
            let fee_usd = deposit_amounts
                .debt
                .checked_mul(U256::from(
                    self.deposit_info_cfg.fee_settings.fee_deposit_bps,
                ))
                .ok_or_else(|| anyhow::anyhow!("Multiplication overflow"))?
                / U256::from(BPS_MAX);

            // TODO: fetch real eth price; keep behavior
            let eth_price = parse_ether("3000")?;
            let fee_eth = fee_usd
                .checked_mul(pow10_u256(18))
                .ok_or_else(|| anyhow::anyhow!("Multiplication overflow"))?
                / eth_price;

            let min_fee = parse_ether(&self.deposit_info_cfg.fee_settings.min_fee_tokens)?;
            let max_fee = parse_ether(&self.deposit_info_cfg.fee_settings.max_fee_tokens)?;
            fee_eth.clamp(min_fee, max_fee)
        };

        self.send_tx(self.pool.address, &data, Some(fee_cap)).await
    }

    pub async fn ensure_allowance(&self) -> anyhow::Result<()> {
        let allowance = self
            .pool
            .asset
            .allowance(self.user, self.pool.address)
            .call()
            .await?;
        let balance = self.pool.asset.balanceOf(self.user).call().await?;
        if allowance >= balance {
            debug!("Sufficient allowance: {}", format_ether(allowance));
            return Ok(());
        }
        let data = self
            .pool
            .asset
            .approve(self.pool.address, balance)
            .calldata()
            .clone();
        self.send_tx(self.pool.asset.address, &data, None).await?;
        debug!(
            "Approved allowance: {}",
            format_units(balance, self.pool.asset.decimals)?
        );
        Ok(())
    }

    async fn price_updates_notification(self: &Arc<Self>, notify: Arc<Notify>) {
        tokio::spawn({
            let this = Arc::clone(&self);
            async move {
                let symbol = this.price_oracle_cfg.symbol.clone();
                loop {
                    tokio::time::sleep(Duration::from_mins(5)).await;
                    let price = match fetch_price(&symbol).await {
                        Ok(p) => p,
                        Err(e) => {
                            error!("Failed to fetch price for {}: {}", symbol, e);
                            continue;
                        }
                    };

                    let prev_price = {
                        let mut lock = this.price.lock().await;
                        let prev = *lock;
                        *lock = price;
                        prev
                    };

                    let price_diff = price - prev_price;
                    let price_diff_rate = if prev_price != 0.0 {
                        (price_diff / prev_price).abs()
                    } else {
                        0.0
                    };

                    if price_diff < 0.0
                        && price_diff_rate >= this.price_oracle_cfg.drop_threshold_rate
                    {
                        notify.notify_one();
                    }
                }
            }
        });
    }

    async fn logs_notification(self: &Arc<Self>, notify: Arc<Notify>) {
        tokio::spawn({
            let this = Arc::clone(&self);
            async move {
                let mut backoff = Duration::from_millis(100);
                let max_backoff = Duration::from_secs(10);
                loop {
                    backoff = (backoff * 2).min(max_backoff);
                    let mut logs_stream = match this.pool.logs_stream().await {
                        Ok(stream) => {
                            backoff = Duration::from_millis(100);
                            stream
                        }
                        Err(e) => {
                            error!("Failed to create logs stream: {}", e);
                            sleep(backoff).await;
                            continue;
                        }
                    };

                    while let Some(_log) = logs_stream.next().await {
                        notify.notify_one();
                    }

                    error!("Logs stream ended. Resubscribing in {:?}", backoff);
                    sleep(backoff).await;
                }
            }
        });
    }

    pub async fn send_tx(
        &self,
        to: Address,
        data: &Bytes,
        fee_cap: Option<U256>,
    ) -> anyhow::Result<String> {
        let gas_limit = 1_000_000u128;
        let gas_price = self.provider.get_gas_price().await?;
        let (gas_tip_cap, gas_fee_cap) = if let Some(fee_cap) = fee_cap {
            let fee = fee_cap.to::<u128>() / gas_limit;
            if fee < gas_price {
                return Err(anyhow::anyhow!(
                    "Fee cap too low: {} wei < gas price {} wei",
                    fee,
                    gas_price
                ));
            }
            (fee, fee - gas_price)
        } else {
            let tip = gas_price * 10;
            (tip, tip + gas_price)
        };

        let tx = TransactionRequest::default()
            .to(to)
            .with_input(data.clone())
            .gas_limit(gas_limit as u64)
            .max_priority_fee_per_gas(gas_tip_cap)
            .max_fee_per_gas(gas_fee_cap);

        let pending = self.provider.send_transaction(tx).await?;
        debug!(
            "Sent transaction to {:?} with hash {:?}",
            to,
            pending.tx_hash()
        );
        Ok(pending.watch().await?.to_string())
    }
}
