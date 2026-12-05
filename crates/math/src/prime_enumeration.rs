//! Prime enumeration using the sieve of Eratosthenes.

/// Returns all primes less than or equal to `upper_bound` in ascending order.
///
/// The bound and the primes use the same integer type. Bounds below two
/// produce an empty vector, including negative signed bounds.
///
/// # Complexity
///
/// - Time: `O(upper_bound log log upper_bound)`
/// - Space: `O(upper_bound)`
/// - Bounds below two take O(1) time and space.
///
/// # Panics
/// Panics if the input type cannot represent two, if a nonnegative sieve
/// length exceeds `usize`, or if a prime cannot be converted back to `T`.
///
/// # Examples
///
/// ```
/// use cp_math::prime_enumeration::enumerate_primes;
///
/// assert_eq!(enumerate_primes(10), vec![2, 3, 5, 7]);
/// assert!(enumerate_primes(1).is_empty());
/// ```
pub fn enumerate_primes<T>(upper_bound: T) -> Vec<T>
where
    T: TryInto<usize> + TryFrom<usize> + PartialOrd,
{
    let two = T::try_from(2).ok().expect("prime type must represent two");
    if upper_bound < two {
        return Vec::new();
    }

    let upper_bound = upper_bound
        .try_into()
        .ok()
        .expect("sieve bound exceeds usize");
    let len = upper_bound
        .checked_add(1)
        .expect("sieve length exceeds usize");
    let mut is_prime = vec![true; len];
    is_prime[0] = false;
    is_prime[1] = false;

    let mut prime = 2;
    while prime <= upper_bound / prime {
        if is_prime[prime] {
            for multiple in (prime * prime..=upper_bound).step_by(prime) {
                is_prime[multiple] = false;
            }
        }
        prime += 1;
    }

    is_prime
        .into_iter()
        .enumerate()
        .filter_map(|(number, prime)| prime.then_some(number))
        .map(|p| {
            T::try_from(p)
                .ok()
                .expect("prime does not fit the result type")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_primes_up_to_upper_bound() {
        assert_eq!(
            enumerate_primes(30),
            vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
        );
    }

    #[test]
    fn handles_small_upper_bounds() {
        assert_eq!(enumerate_primes(0), vec![]);
        assert_eq!(enumerate_primes(1), vec![]);
        assert_eq!(enumerate_primes(2), vec![2]);
    }

    #[test]
    fn preserves_integer_type() {
        assert_eq!(enumerate_primes(7u8), [2u8, 3, 5, 7]);
        assert!(enumerate_primes(-5i64).is_empty());
        assert_eq!(enumerate_primes(3u128), [2u128, 3]);
        assert!(std::panic::catch_unwind(|| enumerate_primes(usize::MAX)).is_err());
        assert!(std::panic::catch_unwind(|| enumerate_primes(u128::MAX)).is_err());
    }

    #[test]
    fn excludes_composite_upper_bound() {
        assert_eq!(enumerate_primes(49).last(), Some(&47));
    }
}
