//! # AMM Math Sandbox
//!
//! WARNING: While actual Solana smart contracts strictly ban floating-point numbers (f64)
//! to ensure determinism and avoid precision issues, this specific off-chain simulator
//! uses f64 to easily translate standard algebraic formulas for learning purposes.
//! //! I intentionally took examples out of the sessions , so please keep that in mind.

#[allow(unused_variables)]
pub mod v2_math {
    /// Calculates the output amount for a swap given reserves and input.
    /// Formula: dy = (y * dx * (1 - fee)) / (x + dx * (1 - fee))
    pub fn calculate_swap_output(reserve_x: f64, reserve_y: f64, input_x: f64, fee: f64) -> f64 {
        if reserve_x <= 0f64 || reserve_y <= 0f64 || input_x <= 0f64 || fee < 0f64 {
            panic!("Invalid Input!");
        }
        if fee >= 1.0 {
            panic!("Fee must be smaller than 1!");
        }
        let input_x_eff = input_x * (1.0 - fee);
        let output_y = (reserve_y / (reserve_x + input_x_eff)) * input_x_eff;
        if output_y.is_finite() {
            output_y
        } else {
            panic!("The output exceeds bounds!");
        }
    }

    /// Calculates the active capital (L) for a given k and price range.
    pub fn calculate_active_capital(k: f64, p_lower: f64, p_upper: f64) -> f64 {
        if k <= 0f64 || p_lower <= 0f64 || p_upper <= 0f64 {
            panic!("Invalid Input!");
        }
        if p_lower > p_upper {
            panic!("Invalid Price Range: lower limit of price range cannot be greater than upper limit!");
        }
        let l_lower = (k / p_upper).sqrt();
        let l_upper = (k / p_lower).sqrt();
        let l = l_upper - l_lower;
        if l.is_finite() {
            l
        } else {
            panic!("The output exceeds bounds!");
        }
    }
}

#[allow(unused_variables)]
pub mod v3_math {
    /// Calculates real reserves for a given liquidity depth and price range.
    pub fn calculate_real_reserves(
        l_depth: f64,
        current_price: f64,
        p_a: f64,
        p_b: f64,
    ) -> (f64, f64) {
        if l_depth <= 0f64 || current_price <= 0f64 || p_a <= 0f64 || p_b <= 0f64 {
            panic!("Invalid Input!");
        }
        if current_price < p_a || current_price > p_b {
            panic!("Invalid Price Range!");
        }
        let reserve_x = l_depth * ((1.0 / current_price.sqrt()) - (1.0 / p_b.sqrt()));
        let reserve_y = l_depth * (current_price.sqrt() - p_a.sqrt());
        if reserve_x.is_finite() && reserve_y.is_finite() {
            (reserve_x, reserve_y)
        } else {
            panic!("The output exceeds bounds!");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::v3_math::calculate_real_reserves;

    use super::v2_math::*;

    #[test]
    fn test_v2_swap() {
        let reserve_x = 100.0;
        let reserve_y = 15000.0;
        let input_x = 10.0;
        let fee_percentage = 0.003;

        let output = calculate_swap_output(reserve_x, reserve_y, input_x, fee_percentage);

        // Assert that the output is approximately 1359.92
        assert!(
            (output - 1359.92).abs() < 0.01,
            "Expected ~1359.92, got {}",
            output
        );
    }

    #[test]
    fn test_active_capital() {
        let k: f64 = 10.0_f64.powi(12);
        let p_lower = 0.99;
        let p_upper = 1.01;

        let output = calculate_active_capital(k, p_lower, p_upper);

        assert!(
            (output - 10000.625).abs() < 0.01,
            "Expected ~10000.625, got {}",
            output
        );
    }

    #[test]
    fn test_real_reserves() {
        let l_depth = 10.0_f64.powi(6);
        let current_price = 1.0;
        let p_a = 0.99;
        let p_b = 1.01;

        let (output_x, output_y) = calculate_real_reserves(l_depth, current_price, p_a, p_b);

        assert!(
            (output_x - 4962.8098).abs() < 0.01 && (output_y - 5012.5629).abs() < 0.01,
            "Expected (~4962.8098, ~5012.5629), got ({}, {})",
            output_x,
            output_y
        );
    }
}
