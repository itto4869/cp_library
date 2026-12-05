/// Prints "Yes" or "No" and a newline in O(1) time and space.
#[macro_export]
macro_rules! yes_no {
    ($b:expr) => {
        $crate::yes_no_custom!($b, "Yes", "No")
    };
}

/// Prints the selected label and a newline. For strings of output length L,
/// this takes O(L + 1) time and O(1) extra space. Other labels use their
/// own `Display` implementation.
#[macro_export]
macro_rules! yes_no_custom {
    ($b:expr, $yes:expr, $no:expr) => {
        println!("{}", if $b { $yes } else { $no })
    };
}

/// Returns "Yes" for true and "No" for false in O(1) time and space.
#[must_use]
pub const fn yes_no(b: bool) -> &'static str {
    yes_no_custom(b, "Yes", "No")
}

/// Borrows the selected label in O(1) time and space. Labels may be unsized.
///
/// ```
/// use cp_utils::yes_no_custom;
/// let yes = String::from("Yes");
/// assert_eq!(yes_no_custom::<str>(true, &yes, "No"), "Yes");
/// assert_eq!(yes_no_custom(false, &[1, 2][..], &[3][..]), &[3]);
/// ```
#[must_use]
pub const fn yes_no_custom<'a, T: ?Sized>(b: bool, yes: &'a T, no: &'a T) -> &'a T {
    if b { yes } else { no }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yes_no() {
        assert_eq!(yes_no(true), "Yes");
        assert_eq!(yes_no(false), "No");
    }

    #[test]
    fn test_yes_no_custom() {
        assert_eq!(yes_no_custom(true, "YES", "NO"), "YES");
        assert_eq!(yes_no_custom(false, "Possible", "Impossible"), "Impossible");
    }

    #[test]
    fn test_yes_no_macro() {
        crate::yes_no!(true);
        crate::yes_no!(false);
    }

    #[test]
    fn test_yes_no_custom_macro() {
        crate::yes_no_custom!(true, "YES", "NO");
        crate::yes_no_custom!(false, "Possible", "Impossible");
    }
}
