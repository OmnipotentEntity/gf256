use std::convert::From;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign};

/// A type that contains a finite field element of order 256.  This field is constructed as a
/// Galois field extention of F2 with the polynomial x^8 + x^4 + x^3 + x + 1
/// There are several selections that are possible to make for this polynomial.  This is the
/// version used by AES, not the version used by the standard RAID6 implementation from mdadm.
/// This is done just in case someone recognizes the polynomial, they might think AES instead of
/// RAID.  Purely psychological.  You can change the polynomial in use very easily by just editing
/// the POLY variable.  There are 30 possible polynomials you can use.  You can find more
/// information at https://codyplanteen.com/notes/rs
///
/// Each element of the field can be thought of as a particular linear combination of the powers of
/// one of the roots of this polynomial (y).  So for instance 11 = 0b00001011 would be y^3 + y + 1.
///
/// Please note, this is not a very practical implementation.  It is designed to be a small
/// and simple implementation to be used in a reverse engineering challenge.  A practical
/// implementation would use precomputed multiplication and inverse tables rather than performing
/// polynomial division, or finding inverses via algorithm.

// The polynomial of the field, x^8 + x^4 + x^3 + x + 1
// Bits for polynom   876543210
pub type AES256 = GF256<0b100011011, 222>;

#[derive(Copy, Clone)]
pub struct GF256<const N: u16, const G: u8> {
    val: u8,
}

impl<const N: u16, const G: u8> Add for GF256<N, G> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            val: self.val ^ other.val,
        }
    }
}

impl<const N: u16, const G: u8> AddAssign for GF256<N, G> {
    fn add_assign(&mut self, other: Self) {
        self.val ^= other.val;
    }
}

// Because the field is characteristic 2, addition is the same as subtraction, so no need to
// implement it.

impl<const N: u16, const G: u8> Mul for GF256<N, G> {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        // Performs polynomial multiplication (with coeffs mod 2)
        let mut product: u16 = 0;

        for i in 0..8 {
            if (other.val >> i) & 1 == 1 {
                product ^= (self.val as u16) << i;
            }
        }

        Self {
            val: Self::reduce(product),
        }
    }
}

impl<const N: u16, const G: u8> MulAssign for GF256<N, G> {
    fn mul_assign(&mut self, other: Self) {
        self.val = (*self * other).val;
    }
}

impl<const N: u16, const G: u8> Div for GF256<N, G> {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        if other.val == 0 {
            panic!("Cannot divide by zero");
        }

        self * other.inverse()
    }
}

impl<const N: u16, const G: u8> DivAssign for GF256<N, G> {
    fn div_assign(&mut self, other: Self) {
        self.val = (*self / other).val;
    }
}

impl<const N: u16, const G: u8> From<u8> for GF256<N, G> {
    fn from(val: u8) -> Self {
        Self { val }
    }
}

impl<const N: u16, const G: u8> GF256<N, G> {
    const POLY: u16 = N;

    // A generator of the field, this is any member of the field that when multiplied by itself
    // cycles through all 255 (non-zero) values of the field before returning to itself.
    pub const GEN: Self = Self { val: G };

    // This function performs polynomial long division and takes the remainder
    fn reduce(x: u16) -> u8 {
        let mut x = x;
        for offset in 0..8 {
            let msb = 15 - offset;

            // if the most significant bit is set, perform division step
            if x >> msb == 1 {
                let poly_shift = 7 - offset;
                let poly = Self::POLY << poly_shift;
                x ^= poly;
            }
        }

        assert!(x < 256, "Error: broken implementation of polynomial reduce");

        x as u8
    }

    // This function finds the inverse of any element in the field.  This is done by simply raising
    // it to the 254th power, this can be accomplished in 11 multiplications as follows.
    // Implemented this inverse algorithm instead of the Extended Euclidean Algorithm (based on
    // GCD) mostly because it's dead simple, not because it's faster.
    fn inverse(self) -> Self {
        // names of numbers are exponents
        let two = self * self;
        let three = self * two;
        let six = three * three;
        let twelve = six * six;
        let fourteen = twelve * two;
        // Might be able to reorder 15 above 14 to ease a data dependency, but I doubt it will
        // matter much performance-wise
        let fifteen = twelve * three;
        let thirty = fifteen * fifteen;
        let sixty = thirty * thirty;
        let one_twenty = sixty * sixty;
        let two_fourty = one_twenty * one_twenty;

        two_fourty * fourteen
    }
}

// We simulate recovery of a 4 disk RAID6 with both data drives dead, and only the two parity
// drives active.  RAID5 is simply xoring the two data drives together.  For our simulated
// RAID6 we assume the following math was used to construct the parity: for any generator g of
// the field (we use a ridiculous selection of 222 = 3**211, instead of the normal choice of 3)
// g^1 D1 + g^2 D2 (normally you would start with g^0 = 1, but we want more mixing)
//
// This takes a little bit of doing, so we have P = D1 + D2 and Q = g D1 + g^2 D2
// We can solve for D1 in the equation in Q through a little bit of algebra.
// D1 = Q * g^-1 + g D2
//
// Now we can use P = D1 + D2 to get an equation in just D2
// P = Q * g^-1 + g D2 + D2
// D2 = (Q * g^-1 + P) * (g + 1)^-1
//
// Then we can xor D2 with P to get D1.  Finally, returns as a tuple (d1, d2)

pub fn decrypt(p: u8, q: u8) -> (u8, u8) {
    let q = AES256::from(q);
    let d2 = (q / AES256::GEN + AES256::from(p)) / (AES256::GEN + AES256::from(1u8));

    // We don't need the Galois Field extention machinary anymore, so strip it out
    let d2 = d2.val;
    let d1 = d2 ^ p;

    (d1, d2)
}

// Computes P and Q parity values for two data bytes, see the above comment for decrypt for details
// Returns a tuple (P, Q)
pub fn encrypt(d1: u8, d2: u8) -> (u8, u8) {
    let p = d1 ^ d2;
    let q = (AES256::from(d2) * AES256::GEN + AES256::from(d1)) * AES256::GEN;

    (p, q.val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_math_shit() {
        // A table of the results for g^n for g=3 up to n = 20
        let expected = vec![
            1, 3, 5, 15, 17, 51, 85, 255, 26, 46, 114, 150, 161, 248, 19, 53, 95, 225, 56, 72,
        ];

        type Test = GF256<0b100011011, 3>;

        let mut results = vec![];
        let generator = Test::GEN;
        let mut acc = Test::from(1u8);

        results.push(acc.val);
        for _ in 1..20 {
            acc *= generator;
            results.push(acc.val);
        }

        assert!(expected == results);
    }

    #[test]
    fn roundtrippable() {
        for i in 0..=255 {
            for j in 0..=255 {
                let (p, q) = encrypt(i, j);
                let (i_, j_) = decrypt(p, q);
                assert!(i == i_ && j == j_);
            }
        }
    }
}
