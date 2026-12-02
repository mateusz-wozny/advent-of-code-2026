use rayon::iter::ParallelIterator;
use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

use rayon::iter::IntoParallelRefIterator;

pub fn display_grid(grid: &[Vec<char>]) {
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }
    println!();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Complex {
    pub re: i64,
    pub im: i64,
}

impl Complex {
    pub const I: Complex = Complex { re: 0, im: 1 };

    pub fn new(re: i64, im: i64) -> Self {
        Complex { re, im }
    }

    pub fn conj(self) -> Self {
        Complex::new(self.re, -self.im)
    }

    /// Rotate 90 degrees clockwise: multiply by -i, i.e. (a, b) -> (b, -a)
    pub fn rot90_cw(self) -> Self {
        Complex::new(self.im, -self.re)
    }

    /// Rotate 90 degrees counterclockwise: multiply by i, i.e. (a, b) -> (-b, a)
    pub fn rot90_ccw(self) -> Self {
        Complex::new(-self.im, self.re)
    }
}

impl Add for Complex {
    type Output = Complex;
    fn add(self, o: Complex) -> Complex {
        Complex::new(self.re + o.re, self.im + o.im)
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, o: Complex) -> Complex {
        Complex::new(self.re - o.re, self.im - o.im)
    }
}

impl Mul for Complex {
    type Output = Complex;
    fn mul(self, o: Complex) -> Complex {
        Complex::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl Neg for Complex {
    type Output = Complex;
    fn neg(self) -> Complex {
        Complex::new(-self.re, -self.im)
    }
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.im >= 0 {
            write!(f, "{} + {}i", self.re, self.im)
        } else {
            write!(f, "{} - {}i", self.re, -self.im)
        }
    }
}

pub fn counter<T>(numbers: &[T]) -> HashMap<T, usize>
where
    T: Ord + std::hash::Hash + Clone + Copy,
{
    let mut count = HashMap::new();
    for number in numbers {
        (*count.entry(*number).or_default()) += 1;
    }
    count
}
pub fn counter_rayon(numbers: &[usize]) -> HashMap<usize, usize> {
    numbers
        .par_iter()
        .fold(HashMap::new, |mut acc, &new| {
            *acc.entry(new).or_default() += 1;
            acc
        })
        .reduce(HashMap::new, |mut a, mut b| {
            if a.len() < b.len() {
                std::mem::swap(&mut a, &mut b);
            }
            for (key, value) in b {
                *a.entry(key).or_default() += value;
            }
            a
        })
}
