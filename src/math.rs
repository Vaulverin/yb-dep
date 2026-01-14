use alloy::primitives::utils::format_ether;
use alloy::primitives::U256;

pub fn adjust_decimals(amount: U256, from_decimals: u8, to_decimals: u8) -> Option<U256> {
    if from_decimals == to_decimals {
        return Some(amount);
    }
    if from_decimals < to_decimals {
        amount.checked_mul(pow10_u256((to_decimals - from_decimals) as u32))
    } else {
        amount.checked_div(pow10_u256((from_decimals - to_decimals) as u32))
    }
}

pub fn pow10_u256(n: u32) -> U256 {
    U256::from(10u64).pow(U256::from(n))
}

// available_debt = debt/2 - value_oracle, error if <= 0
pub fn calc_available_debt(debt: U256, value_oracle: U256) -> anyhow::Result<U256> {
    let debt_cap = debt / U256::from(2u8);
    if debt_cap <= value_oracle {
        return Err(anyhow::anyhow!(
            "No available debt: value_oracle ({}) >= debt_cap ({})",
            format_ether(value_oracle),
            format_ether(debt_cap)
        ));
    }
    Ok(debt_cap - value_oracle)
}

// available_asset = available_debt * 1e18 / price_oracle - safety_margin
pub fn calc_available_deposit(available_debt: U256, price_oracle: U256) -> anyhow::Result<U256> {
    let factor = pow10_u256(18);
    let available_asset = available_debt
        .checked_mul(factor)
        .ok_or_else(|| anyhow::anyhow!("Multiplication overflow"))?
        / price_oracle;

    // subtract safety margin 0.5 token (1e18 / 2)
    let safety_margin = pow10_u256(18) / U256::from(2u8);
    if available_asset > safety_margin {
        Ok(available_asset - safety_margin)
    } else {
        Ok(U256::from(0))
    }
}
