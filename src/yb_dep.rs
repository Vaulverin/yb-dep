use crate::notify::NotifyService;
use alloy::primitives::utils::format_units;
use std::sync::Arc;
use tracing::{error, info};

pub async fn run(config: crate::config::Config) {
    let client = &Arc::new(
        crate::yb_client::YbClient::build(
            config.private_key.parse().expect("Invalid private key"),
            &config.rpc_url,
            config.deposit_info.clone(),
            config.price_oracle.clone(),
            config.alert_only.clone(),
        )
        .await
        .expect("Failed to build YbClient"),
    );

    if config.alert_only.is_some() {
        info!("Running in alert-only mode");
    } else {
        info!("Running in deposit mode");
        client
            .ensure_allowance()
            .await
            .map_err(|e| {
                error!("Failed to ensure allowance: {e}");
                e
            })
            .unwrap();
    }

    let notify_service = NotifyService::new(
        config.notifications.clone(),
        config.error_notifications.clone(),
    );

    let notification = client.get_updates_notification().await;

    notification.notify_one(); // Initial notification to start the loop

    loop {
        notification.notified().await;
        let deposit_amounts = match client.compute_deposit_amounts().await {
            Ok(amounts) => amounts,
            Err(e) => {
                error!("{e}");
                continue;
            }
        };

        let asset_units = format_units(deposit_amounts.assets, client.pool.asset.decimals)
            .expect("Failed to format units");
        let asset_float: f64 = asset_units.parse().unwrap_or(0.0);

        if let Some(_) = &config.alert_only {
            notify_service
                .send_alert(format!(
                    "Deposit available:\nAssets={:.2} {}",
                    asset_float, client.pool.asset.symbol
                ))
                .await;
            continue;
        }

        match client.deposit(deposit_amounts).await {
            Ok(tx_hash) => {
                info!("Deposit successful, tx hash: {:?}", tx_hash);
                notify_service
                    .send_alert(format!(
                        "Deposit successful:\nTxHash={}\nAssets={:.2} {}",
                        tx_hash, asset_float, client.pool.asset.symbol
                    ))
                    .await;
            }
            Err(e) => {
                error!("Error during deposit: {e}");
                notify_service
                    .send_error(format!("Deposit failed:\nError={e}"))
                    .await;
            }
        }

        notification.notify_one(); // Notify to check again
    }
}
