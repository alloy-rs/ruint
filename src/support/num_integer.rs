//! Support for the [`num-integer`](https://crates.io/crates/num-integer) crate.

#![cfg(feature = "num-integer")]

use crate::Uint;
use num_integer::{ExtendedGcd, Integer};

impl<const BITS: usize, const LIMBS: usize> Integer for Uint<BITS, LIMBS> {
    #[inline]
    #[track_caller]
    fn div_floor(&self, other: &Self) -> Self {
        Self::wrapping_div(*self, *other)
    }

    #[inline]
    #[track_caller]
    fn mod_floor(&self, other: &Self) -> Self {
        Self::wrapping_rem(*self, *other)
    }

    #[inline]
    fn gcd(&self, other: &Self) -> Self {
        <Self>::gcd(*self, *other)
    }

    #[inline]
    #[track_caller]
    fn lcm(&self, other: &Self) -> Self {
        <Self>::lcm(*self, *other).unwrap()
    }

    #[inline]
    fn is_multiple_of(&self, other: &Self) -> bool {
        if other.is_zero() {
            return self.is_zero();
        }
        *self % *other == Self::ZERO
    }

    #[inline]
    fn is_even(&self) -> bool {
        !self.bit(0)
    }

    #[inline]
    fn is_odd(&self) -> bool {
        self.bit(0)
    }

    #[inline]
    #[track_caller]
    fn div_rem(&self, other: &Self) -> (Self, Self) {
        <Self>::div_rem(*self, *other)
    }

    #[inline]
    #[track_caller]
    fn div_ceil(&self, other: &Self) -> Self {
        <Self>::div_ceil(*self, *other)
    }

    #[inline]
    #[track_caller]
    fn div_mod_floor(&self, other: &Self) -> (Self, Self) {
        // Same as `div_rem` for unsigned integers.
        <Self>::div_rem(*self, *other)
    }

    #[inline]
    fn extended_gcd(&self, other: &Self) -> ExtendedGcd<Self> {
        // `gcd_extended` returns non-negative coefficients with
        // `gcd = self ⋅ x - other ⋅ y` if `sign` and
        // `gcd = other ⋅ y - self ⋅ x` otherwise. `ExtendedGcd` promises
        // `gcd = self ⋅ x + other ⋅ y`, which for an unsigned type holds modulo
        // `2^BITS`, so negate the coefficient that carries the minus sign.
        let (gcd, x, y, sign) = <Self>::gcd_extended(*self, *other);
        let (x, y) = if sign {
            (x, y.wrapping_neg())
        } else {
            (x.wrapping_neg(), y)
        };
        ExtendedGcd { gcd, x, y }
    }

    #[inline]
    fn dec(&mut self) {
        *self -= Self::ONE;
    }

    #[inline]
    fn inc(&mut self) {
        *self += Self::ONE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{const_for, nlimbs};
    use proptest::{proptest, test_runner::Config};

    #[test]
    fn test_extended_gcd() {
        // Bézout identity `gcd = a ⋅ x + b ⋅ y`, which holds modulo `2^BITS`.
        let e = Integer::extended_gcd(&Uint::<64, 1>::from(12), &Uint::<64, 1>::from(8));
        assert_eq!(e.gcd, Uint::<64, 1>::from(4));
        assert_eq!(e.x, Uint::<64, 1>::from(1));
        assert_eq!(e.y, Uint::<64, 1>::from(1).wrapping_neg());

        const_for!(BITS in SIZES {
            const LIMBS: usize = nlimbs(BITS);
            type U = Uint<BITS, LIMBS>;
            let config = Config { cases: 5, ..Default::default() };
            proptest!(config, |(a: U, b: U)| {
                let ExtendedGcd { gcd, x, y } = Integer::extended_gcd(&a, &b);
                assert_eq!(gcd, a.gcd(b));
                assert_eq!(a.wrapping_mul(x).wrapping_add(b.wrapping_mul(y)), gcd);
            });
        });
    }

    #[test]
    fn test_is_even() {
        let mut a = Uint::<64, 1>::from(0u32);
        for _ in 0..10 {
            a.inc();
            assert_eq!(a.is_even(), a.to::<u64>() % 2 == 0);
            assert_eq!(a.is_odd(), a.to::<u64>() % 2 != 0);
        }
    }
}
