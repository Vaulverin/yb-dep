# yb-dep

yb-dep monitors a YB liquidity pool and either alerts or automatically deposits when the pool becomes underfilled. It watches on-chain events for pool activity and also triggers checks on price drops from a Binance spot price oracle. Notifications and errors are sent via Telegram.

## How it works

- Connects to the pool contract and asset token using an RPC endpoint.
- Subscribes to pool logs (Withdraw, AllocateStablecoins) and triggers checks on new logs.
- Polls a Binance spot price every 5 minutes; if it drops by the configured threshold, it triggers a check.
- Computes available deposit capacity based on on-chain debt, oracle values, and a safety margin.
- In alert-only mode, sends a Telegram message with the available amount.
- In deposit mode, ensures ERC-20 allowance and submits a deposit transaction with slippage and fee caps.

## Manual

### Prerequisites

- Rust toolchain (edition 2024).
- A websocket-capable RPC URL for the target chain.
- A funded wallet for deposit mode.
- Telegram bot token and chat ID(s) for notifications.

### Setup

1. Copy the example config and fill in values:

   ```bash
   cp config.toml.example config.toml
   ```

2. Edit `config.toml` with your RPC URL, private key, pool address, and Telegram settings.

### Run

```bash
cargo run -- -c config.toml
```

### Alert-only mode

To disable deposits and only send alerts, enable the `[alert_only]` section in the config. When that section is present, the binary skips approvals and never sends deposit transactions. `deposit_info.pool_address` is still required so the tool can read pool state.

### Notes

- Price updates are fetched from `https://api.binance.com` using the configured symbol.
- Log subscriptions retry with exponential backoff if the stream drops.
- The bot sends alerts to `notifications` and errors to `error_notifications` (or `notifications` if the error section is omitted).

## Project layout

- `src/main.rs`: CLI entrypoint and logging setup.
- `src/yb_dep.rs`: main loop that computes availability and triggers alerts/deposits.
- `src/yb_client.rs`: on-chain interactions, price polling, and transaction logic.
- `src/notify.rs`: Telegram notifications.
- `src/config.rs`: config loading and schema.
