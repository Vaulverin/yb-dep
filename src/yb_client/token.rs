use crate::yb_client::contracts;
use alloy::network::Ethereum;
use alloy::primitives::Address;
use alloy::providers::Provider;
use contracts::IERC20;
use std::ops::Deref;

pub struct Token<P>
where
    P: Provider<Ethereum> + Clone,
{
    contract: IERC20::IERC20Instance<P>,
    pub address: Address,
    pub symbol: String,
    pub decimals: u8,
}

impl<P> Token<P>
where
    P: Provider<Ethereum> + Clone,
{
    pub async fn load(address: Address, provider: P) -> anyhow::Result<Token<P>>
    {
        let erc20 = IERC20::new(address, provider.clone());

        let multicall = provider
            .multicall()
            .add(erc20.symbol())
            .add(erc20.decimals());

        let (symbol, decimals) = multicall.aggregate3_value().await?;

        Ok(Token {
            contract: erc20,
            address,
            symbol: symbol?,
            decimals: decimals?,
        })
    }
}

impl<P> Deref for Token<P>
where
    P: Provider<Ethereum> + Clone,
{
    type Target = IERC20::IERC20Instance<P>;
    fn deref(&self) -> &Self::Target {
        &self.contract
    }
}