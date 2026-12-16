use num_complex::Complex64;
use std::ops::{Index, IndexMut};

#[derive(Debug, PartialEq)]
pub struct Matrix {
   dimension: (usize, usize),
   m: Vec<Complex64>, 
}

impl Matrix {
    pub fn new(n: 
        (usize, usize)) -> Self {
        Matrix {
            dimension: n,
            m: vec![Complex64::new(0.0, 0.0); n.1 * n.0],
        }
    }

    pub fn dagger(&self) -> Matrix {
        let mut self_dagger = Matrix::new((self.dimension.1, self.dimension.0));
        for row in 0..self.dimension.0 {
            for col in 0..self.dimension.1 {
                self_dagger[(col, row)] = self[(row, col)].conj();
            }
        }
        return self_dagger;
    }
}


impl Index<(usize, usize)>for Matrix {
    type Output = Complex64;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        debug_assert!(row < self.dimension.0 && col < self.dimension.1);
        &self.m[row * self.dimension.1 + col]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        debug_assert!(row < self.dimension.0 && col < self.dimension.1);
        &mut self.m[row * self.dimension.1 + col]
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

   #[test]
    fn dagger_functions_correctly() {
        let m = Matrix {dimension: (2,2), m: vec![Complex64::new(1.0, 0.0), Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0)]};
        let y = Matrix {dimension: (2,2), m: vec![Complex64::new(0.0, 0.0), Complex64::new(0.0, -1.0), Complex64::new(0.0, 1.0), Complex64::new(0.0, 0.0)]};

        assert_eq!(m.dagger(), Matrix {dimension: (2,2), m: vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0), Complex64::new(-1.0, 0.0)]});
        assert_eq!(y.dagger(), Matrix {dimension: (2,2), m: vec![Complex64::new(0.0, 0.0), Complex64::new(0.0, -1.0), Complex64::new(0.0, 1.0), Complex64::new(0.0, 0.0)]});

    }
}
