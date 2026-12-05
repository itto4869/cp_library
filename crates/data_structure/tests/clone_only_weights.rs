use std::ops::{Add, Mul, Neg, Sub};

use ac_library::{LazySegtree, MapMonoid};
use cp_data_structure::lazy_segtree_map_monoid::{
    RangeAddMax, RangeAddMin, RangeAddSum, RangeAffineSum, RangeAssignMax, RangeAssignMin,
    RangeAssignSum, SumLen,
};
use cp_data_structure::prefix_sum::prefix_sum;
use cp_data_structure::weighted_dsu::WeightedDsu;

#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
struct Weight(i64);

impl Add for Weight {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Weight {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Mul for Weight {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
}

impl Neg for Weight {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl TryFrom<usize> for Weight {
    type Error = std::num::TryFromIntError;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        i64::try_from(value).map(Self)
    }
}

#[test]
fn prefix_sums_and_potentials() {
    assert_eq!(
        prefix_sum(&[Weight(3), Weight(-5)]),
        [Weight(0), Weight(3), Weight(-2)]
    );
    let mut dsu = WeightedDsu::new(3);
    dsu.merge(0, 1, Weight(-2));
    dsu.merge(2, 0, Weight(5));
    assert_eq!(dsu.diff(2, 1), Some(Weight(3)));
    assert_eq!(dsu.diff(1, 2), Some(Weight(-3)));
}

#[test]
fn range_sums_and_actions() {
    let leaves = vec![SumLen::new(Weight(1)); 3];
    let mut add = LazySegtree::<RangeAddSum<Weight>>::from(leaves.clone());
    add.apply_range(.., Weight(-1));
    assert_eq!(add.all_prod().sum, Weight(0));
    let mut assign = LazySegtree::<RangeAssignSum<Weight>>::from(leaves.clone());
    assign.apply_range(1.., Some(Weight(3)));
    assert_eq!(assign.prod(..).sum, Weight(7));
    let mut affine = LazySegtree::<RangeAffineSum<Weight>>::from(leaves);
    affine.apply_range(.., (Weight(2), Weight(1)));
    affine.apply_range(.., (Weight(3), Weight(-2)));
    assert_eq!(affine.prod(1..2).sum, Weight(7));
}

#[test]
fn ordered_values() {
    let values = vec![Some(Weight(2)), Some(Weight(8))];
    let mut min = LazySegtree::<RangeAddMin<Weight>>::from(values.clone());
    min.apply_range(.., Weight(-3));
    assert_eq!(min.all_prod(), Some(Weight(-1)));
    let mut max = LazySegtree::<RangeAddMax<Weight>>::from(values);
    max.apply_range(.., Weight(-3));
    assert_eq!(max.all_prod(), Some(Weight(5)));

    let words = vec![Some(String::from("a")), Some(String::from("z"))];
    let mut min = LazySegtree::<RangeAssignMin<String>>::from(words.clone());
    min.apply_range(0..1, Some(String::from("m")));
    assert_eq!(min.all_prod().as_deref(), Some("m"));
    let mut max = LazySegtree::<RangeAssignMax<String>>::from(words);
    max.apply_range(1.., Some(String::from("b")));
    assert_eq!(max.all_prod().as_deref(), Some("b"));
    assert_eq!(
        RangeAssignMax::<String>::mapping(&Some("x".into()), &None),
        None
    );
}
