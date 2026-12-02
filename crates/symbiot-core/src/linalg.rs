//! Dense linear solve.

use crate::error::SolveError;

/// Pivots at or below this magnitude are treated as zero.
///
/// The threshold is absolute, not relative to the column scale, so a circuit
/// whose conductances are all far below 1e-12 S (tens of GΩ) is reported as
/// singular even though it is solvable. Deliberately unchanged here; making it
/// relative is a numerics change and belongs with P2.
const PIVOT_EPSILON: f64 = 1e-12;

/// The seam between assembling a circuit and solving the matrix it produced.
///
/// A solver reports `Singular` with a matrix row index.
/// The caller translates it to a solution index, because the matrix has no ground row.
pub trait LinearSolver {
    /// Solves `matrix * x = rhs`. Both arguments are read, not consumed, so a
    /// caller that wants to keep its assembly can.
    fn solve(&self, matrix: &[Vec<f64>], rhs: &[f64]) -> Result<Vec<f64>, SolveError>;
}

/// Gaussian elimination with partial pivoting: the default until a measurement
/// says a factored or sparser solver pays for itself.
pub struct DenseSolver;

impl LinearSolver for DenseSolver {
    fn solve(&self, matrix: &[Vec<f64>], rhs: &[f64]) -> Result<Vec<f64>, SolveError> {
        let mut matrix = matrix.to_vec();
        let mut rhs = rhs.to_vec();
        gaussian_solve(&mut matrix, &mut rhs)
    }
}

/// Solves `matrix * x = rhs` by Gaussian elimination with partial pivoting.
/// Both arguments are consumed and left in reduced form.
pub(crate) fn gaussian_solve(
    matrix: &mut [Vec<f64>],
    rhs: &mut [f64],
) -> Result<Vec<f64>, SolveError> {
    let n = rhs.len();

    for col in 0..n {
        // Partial pivot: pick the largest magnitude in this column.
        let mut pivot = col;
        let mut max = matrix[col][col].abs();
        for (r, row) in matrix.iter().enumerate().skip(col + 1) {
            if row[col].abs() > max {
                max = row[col].abs();
                pivot = r;
            }
        }
        if max < PIVOT_EPSILON {
            return Err(SolveError::Singular { index: col });
        }
        if pivot != col {
            matrix.swap(col, pivot);
            rhs.swap(col, pivot);
        }

        let pv = matrix[col][col];
        for r in (col + 1)..n {
            let factor = matrix[r][col] / pv;
            if factor != 0.0 {
                let (head, tail) = matrix.split_at_mut(r);
                let pivot_row = &head[col];
                let row = &mut tail[0];
                for (v, p) in row[col..].iter_mut().zip(&pivot_row[col..]) {
                    *v -= factor * p;
                }
                rhs[r] -= factor * rhs[col];
            }
        }
    }

    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = rhs[i];
        for j in (i + 1)..n {
            sum -= matrix[i][j] * x[j];
        }
        x[i] = sum / matrix[i][i];
    }
    Ok(x)
}
