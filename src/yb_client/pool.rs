use crate::yb_client;
use crate::yb_client::token::Token;
use alloy::network::Ethereum;
use alloy::primitives::{Address, U256};
use alloy::providers::{DynProvider, Provider};
use alloy::pubsub::SubscriptionStream;
use alloy::rpc::types::{Filter, Log};
use contracts::{AMM, CRYPTOPOOL, LT};
use std::ops::Deref;
use yb_client::contracts;

pub struct Pool<P>
where
    P: Provider<Ethereum> + Clone,
{
    pub address: Address,
    pub asset: Token<P>,
    contract: LT::LTInstance<P>,
    amm_contract: AMM::AMMInstance<P>,
    crypto_pool_contract: CRYPTOPOOL::CRYPTOPOOLInstance<P>,
}

#[derive(Debug)]
pub struct DepositData {
    pub user_balance: U256,
    pub debt: U256,
    pub value_oracle: U256,
    pub price_oracle: U256,
}

impl<P> Pool<P>
where
    P: Provider<Ethereum> + Clone,
{
    pub async fn load(address: Address, provider: P) -> anyhow::Result<Pool<P>> {
        let contract = LT::new(address, provider.clone());

        let multicall = provider
            .multicall()
            .add(contract.ASSET_TOKEN())
            .add(contract.CRYPTOPOOL())
            .add(contract.amm());

        let (asset_addr, crypto_pool, amm) = multicall.aggregate3_value().await?;

        let asset = Token::load(asset_addr?, provider.clone()).await?;

        Ok(Pool {
            address,
            asset,
            contract,
            amm_contract: AMM::new(amm?, provider.clone()),
            crypto_pool_contract: CRYPTOPOOL::new(crypto_pool?, provider.clone()),
        })
    }

    pub async fn fetch_deposit_data(&self, user: Address) -> anyhow::Result<DepositData> {
        let multicall = self
            .contract
            .provider()
            .multicall()
            .add(self.asset.balanceOf(user))
            .add(self.amm_contract.max_debt())
            .add(self.amm_contract.value_oracle())
            .add(self.crypto_pool_contract.price_oracle());

        let (user_balance, debt, value_oracle, price_oracle) = multicall.aggregate3_value().await?;

        Ok(DepositData {
            user_balance: user_balance?,
            debt: debt?,
            value_oracle: match value_oracle? {
                (_p_o, value) => value,
            },
            price_oracle: price_oracle?,
        })
    }

    pub async fn logs_stream(&self) -> anyhow::Result<SubscriptionStream<Log>> {
        let filter = &Filter::new().address(self.address).events(vec![
            "Withdraw(address,address,address,uint256,uint256)",
            "AllocateStablecoins(address,uint256,uint256)",
        ]);

        Ok(self
            .contract
            .provider()
            .subscribe_logs(&filter)
            .await?
            .into_stream())
    }
}

impl Deref for Pool<DynProvider<Ethereum>> {
    type Target = LT::LTInstance<DynProvider<Ethereum>>;
    fn deref(&self) -> &Self::Target {
        &self.contract
    }
}
