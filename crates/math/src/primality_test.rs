//! Deterministic Miller-Rabin primality testing.

pub(crate) const SMALL_PRIMES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// Returns whether the integer `n` is prime.
///
/// Values below two, including negative integers, return `false`.
/// The test is deterministic through `u64::MAX` and uses `u128` for
/// intermediate products to avoid overflow.
///
/// # Complexity
///
/// Takes O(log n) time for n >= 2, O(1) time otherwise, and O(1) extra space.
///
/// # Panics
///
/// Panics if `T` cannot represent two or if a value at least two cannot
/// be converted to `u64`.
///
/// # Examples
///
/// ```
/// use cp_math::primality_test::is_prime;
///
/// assert!(is_prime(1_000_000_007u64));
/// assert!(!is_prime(91));
/// assert!(!is_prime(-7));
/// ```
pub fn is_prime<T>(n: T) -> bool
where
    T: PartialOrd + TryInto<u64> + TryFrom<u64>,
{
    let two = T::try_from(2).ok().expect("input type must represent two");
    if n < two {
        return false;
    }
    let n = n.try_into().ok().expect("input must fit u64");
    for prime in SMALL_PRIMES {
        if n.is_multiple_of(prime) {
            return n == prime;
        }
    }

    let exponent_of_two = (n - 1).trailing_zeros();
    let odd_part = (n - 1) >> exponent_of_two;

    // These bases make Miller-Rabin deterministic for every 64-bit integer.
    const BASES: [u64; 7] = [2, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022];
    'next_base: for base in BASES {
        let base = base % n;
        if base == 0 {
            continue;
        }

        let mut value = mod_pow(base, odd_part, n);
        if value == 1 || value == n - 1 {
            continue;
        }
        for _ in 1..exponent_of_two {
            value = mod_mul(value, value, n);
            if value == n - 1 {
                continue 'next_base;
            }
        }
        return false;
    }
    true
}

pub(crate) fn mod_mul(lhs: u64, rhs: u64, modulo: u64) -> u64 {
    (lhs as u128 * rhs as u128 % modulo as u128) as u64
}

fn mod_pow(mut base: u64, mut exponent: u64, modulo: u64) -> u64 {
    let mut result = 1u64;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mod_mul(result, base, modulo);
        }
        base = mod_mul(base, base, modulo);
        exponent >>= 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::is_prime;
    use crate::prime_enumeration::enumerate_primes;

    #[test]
    fn handles_small_and_signed_inputs() {
        assert!(!is_prime(i128::MIN));
        assert!(!is_prime(-7i8));
        assert!(!is_prime(0u8));
        assert!(!is_prime(1));
        assert!(is_prime(2usize));
        assert!(is_prime(97u128));
    }

    #[test]
    fn matches_sieve() {
        let primes: Vec<_> = (0..=100_000).filter(|&n| is_prime(n)).collect();
        assert_eq!(primes, enumerate_primes(100_000));
    }

    #[test]
    fn rejects_strong_pseudoprimes() {
        assert!(!is_prime(3_215_031_751u32));
        assert!(!is_prime(341_550_071_728_321u64));
        assert!(!is_prime(3_825_123_056_546_413_051u64));
    }

    #[test]
    fn handles_values_near_u64_max() {
        assert!(is_prime(18_446_744_073_709_551_557u64));
        assert!(!is_prime(4_294_967_291u64.pow(2)));
        assert!(!is_prime(u64::MAX));
    }

    #[test]
    #[should_panic(expected = "input must fit u64")]
    fn rejects_values_above_u64_max() {
        is_prime(u64::MAX as u128 + 1);
    }
}
