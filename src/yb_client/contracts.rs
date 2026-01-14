use alloy::sol;

sol! {
    /// ERC20 Token Interface
    #[derive(Debug)]
    #[sol(rpc)]
    contract IERC20 {
        function balanceOf(address owner) external view returns (uint256);
        function symbol() external view returns (string);
        function decimals() external view returns (uint8);
        function allowance(address owner, address spender) external view returns (uint256);
        function approve(address spender, uint256 amount) external returns (bool);
    }
}

sol! {
    /// LT interface (YB Pool)
    #[sol(rpc)]
    LT,
    r#"[
      {"name":"deposit","type":"function","inputs":[{"name":"assets","type":"uint256"},{"name":"debt","type":"uint256"},{"name":"min_shares","type":"uint256"}],"outputs":[{"name":"","type":"uint256"}],"stateMutability":"nonpayable"},
      {"name":"preview_deposit","type":"function","inputs":[{"name":"assets","type":"uint256"},{"name":"debt","type":"uint256"},{"name":"raise_overflow","type":"bool"}],"outputs":[{"name":"","type":"uint256"}],"stateMutability":"view"},
      {"name":"stablecoin_allocated","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"stablecoin_allocation","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"amm","type":"function","inputs":[],"outputs":[{"type":"address"}],"stateMutability":"view"},
      {"name":"agg","type":"function","inputs":[],"outputs":[{"type":"address"}],"stateMutability":"view"},
      {"name":"CRYPTOPOOL","type":"function","inputs":[],"outputs":[{"type":"address"}],"stateMutability":"view"},
      {"name":"ASSET_TOKEN","type":"function","inputs":[],"outputs":[{"type":"address"}],"stateMutability":"view"},
      {"name":"liquidity","type":"function","inputs":[],"outputs":[{"components":[{"name":"admin","type":"int256"},{"name":"total","type":"uint256"},{"name":"ideal_staked","type":"uint256"},{"name":"staked","type":"uint256"}],"name":"","type":"tuple"}], "stateMutability":"view"},
      {"anonymous":false,"inputs":[{"indexed":true,"name":"sender","type":"address"},{"indexed":true,"name":"receiver","type":"address"},{"indexed":true,"name":"owner","type":"address"},{"indexed":false,"name":"assets","type":"uint256"},{"indexed":false,"name":"shares","type":"uint256"}],"name":"Withdraw","type":"event"},
      {"anonymous":false,"inputs":[{"indexed":true,"name":"allocator","type":"address"},{"indexed":false,"name":"stablecoin_allocation","type":"uint256"},{"indexed":false,"name":"stablecoin_allocated","type":"uint256"}],"name":"AllocateStablecoins","type":"event"}
    ]"#
}

sol! {
    /// AMM interface
    #[sol(rpc)]
    AMM,
    r#"[
      {"name":"max_debt","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"get_debt","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"value_oracle","type":"function","inputs":[],"outputs":[{"components":[{"name":"p_o","type":"uint256"},{"name":"value","type":"uint256"}],"name":"","type":"tuple"}],"stateMutability":"view"}
    ]"#
}

sol! {
    /// Aggregator interface
    #[sol(rpc)]
    AGG,
    r#"[
      {"name":"price","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"price_w","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"}
    ]"#
}

sol! {
    /// CryptoPool interface
    #[sol(rpc)]
    CRYPTOPOOL,
    r#"[
      {"name":"price_scale","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"},
      {"name":"price_oracle","type":"function","inputs":[],"outputs":[{"type":"uint256"}],"stateMutability":"view"}
    ]"#
}