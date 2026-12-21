use crate::errors::Error;

/// Validates a top-up amount: it must be strictly positive (#1165).
///
/// Shared by every top-up entry point (`top_up`, `top_up_by_funder`,
/// `top_up_and_extend`, and the new `top_up_with_rate_recalc`) so the
/// "amount must be > 0" rule lives in one place instead of being
/// re-implemented ad hoc at each call site.
pub fn validate_topup_amount(amount: i128) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_and_negative() {
        assert_eq!(validate_topup_amount(0), Err(Error::InvalidAmount));
        assert_eq!(validate_topup_amount(-1), Err(Error::InvalidAmount));
        assert_eq!(validate_topup_amount(i128::MIN), Err(Error::InvalidAmount));
    }

    #[test]
    fn accepts_positive() {
        assert_eq!(validate_topup_amount(1), Ok(()));
        assert_eq!(validate_topup_amount(i128::MAX), Ok(()));
    }
}
