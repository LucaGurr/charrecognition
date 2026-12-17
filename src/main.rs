use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    rows: u32,
    cols: u32,
    data: Vec<f64>,
}

impl Matrix {
    fn new(rows: u32, cols: u32, init_val: f64) -> Self {
        Self {
            rows,
            cols,
            data: vec![init_val; (rows * cols) as usize],
        }
    }

    fn print(matrix: &Matrix) {
        for r in 0..matrix.rows {
            for c in 0..matrix.cols {
                let index = (r * matrix.cols + c) as usize;
                print!("{} ", matrix.data[index]);
            }
            println!();
        }
    }

    fn index(row: u32, col: u32, matrix: &Matrix) -> usize {
        if row >= matrix.rows || col >= matrix.cols {
            panic!(
                "index out of bounds: ({row}, {col}) for matrix of shape ({}, {})",
                matrix.rows, matrix.cols
            );
        }
        (row * matrix.cols + col) as usize
    }

    fn get(row: u32, col: u32, matrix: &Matrix) -> f64 {
        let index = Self::index(row, col, matrix);
        matrix.data[index]
    }

    fn set(row: u32, col: u32, value: f64, matrix: &mut Matrix) {
        let index = Self::index(row, col, matrix);
        matrix.data[index] = value;
    }
}

impl Index<(u32, u32)> for Matrix {
    type Output = f64;

    fn index(&self, (row, col): (u32, u32)) -> &Self::Output {
        let index = Matrix::index(row, col, self);
        &self.data[index]
    }
}

impl IndexMut<(u32, u32)> for Matrix {
    fn index_mut(&mut self, (row, col): (u32, u32)) -> &mut Self::Output {
        let index = Matrix::index(row, col, self);
        &mut self.data[index]
    }
}

fn main() {
    let mut a = Matrix::new(2, 3, 0.0);
    a.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
    Matrix::print(&a);
}

#[test]
fn test_matrix_get() {
    let a = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    assert!(Matrix::get(0, 0, &a) == 10.0, "0, 0 does not equal 10");
    assert!(Matrix::get(1, 1, &a) == 50.0, "1, 1 does not equal 50");
    assert!(Matrix::get(1, 2, &a) == 60.0, "1, 2 does not equal 60");
}

#[test]
fn test_matrix_set() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    Matrix::set(1, 1, 99.0, &mut m);
    assert!(Matrix::get(1, 1, &m) == 99.0, "set did not update (1, 1)");
    // only the targeted cell changed
    assert!(Matrix::get(0, 0, &m) == 10.0);
    assert!(Matrix::get(0, 1, &m) == 20.0);
    assert!(Matrix::get(0, 2, &m) == 30.0);
    assert!(Matrix::get(1, 0, &m) == 40.0);
    assert!(Matrix::get(1, 2, &m) == 60.0);
}

#[test]
fn test_matrix_index_trait_read() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    assert!(m[(0, 0)] == 10.0);
    assert!(m[(0, 2)] == 30.0);
    assert!(m[(1, 1)] == 50.0);
    assert!(m[(1, 2)] == 60.0);
}

#[test]
fn test_matrix_index_mut_write() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    m[(1, 0)] = 7.0;
    assert!(Matrix::get(1, 0, &m) == 7.0);
    // only the targeted cell changed
    assert!(m[(0, 0)] == 10.0);
    assert!(m[(1, 1)] == 50.0);
}

#[test]
fn test_matrix_index_agrees_with_get() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    for r in 0..m.rows {
        for c in 0..m.cols {
            assert!(m[(r, c)] == Matrix::get(r, c, &m), "mismatch at ({r}, {c})");
        }
    }
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_get_row_oob_panics() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    let _ = Matrix::get(2, 0, &m);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_get_col_oob_panics() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    let _ = Matrix::get(0, 3, &m);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_set_row_oob_panics() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    Matrix::set(2, 0, 1.0, &mut m);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_set_col_oob_panics() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    Matrix::set(0, 3, 1.0, &mut m);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_index_trait_row_oob_panics() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    let _ = m[(2, 0)];
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_index_trait_col_oob_panics() {
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    let _ = m[(0, 3)];
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_index_mut_row_oob_panics() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    m[(2, 0)] = 1.0;
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_matrix_index_mut_col_oob_panics() {
    let mut m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    m[(0, 3)] = 1.0;
}

// Potential issues / edge-case tests (document current behavior)

#[test]
fn test_new_fills_with_init_val() {
    let m = Matrix::new(2, 3, 7.0);
    assert!(m.rows == 2);
    assert!(m.cols == 3);
    assert!(m.data.len() == 6);
    for v in &m.data {
        assert!(*v == 7.0);
    }
}

#[test]
fn test_new_zero_by_zero_is_empty() {
    let m = Matrix::new(0, 0, 1.0);
    assert!(m.data.is_empty());
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_get_on_empty_matrix_panics() {
    let m = Matrix::new(0, 0, 0.0);
    let _ = Matrix::get(0, 0, &m);
}

#[test]
fn test_set_then_get_roundtrip() {
    let mut m = Matrix::new(2, 2, 0.0);
    Matrix::set(0, 0, 1.5, &mut m);
    Matrix::set(0, 1, -2.0, &mut m);
    Matrix::set(1, 0, 0.0, &mut m);
    Matrix::set(1, 1, 3.14, &mut m);
    assert!(Matrix::get(0, 0, &m) == 1.5);
    assert!(Matrix::get(0, 1, &m) == -2.0);
    assert!(Matrix::get(1, 0, &m) == 0.0);
    assert!(Matrix::get(1, 1, &m) == 3.14);
}

// --- Potential issues / edge cases (documented) ---
// Issue: `data` is a plain public-ish field (same-module accessible) and can be
// desynced from rows*cols (e.g. `m.data = vec![1.0]` after new). Bounds checks
// validate row/col against rows/cols, not against data.len(), so a desynced
// matrix can panic with a Vec index panic instead of our "index out of bounds".
// Issue: `rows * cols` is computed as u32 in `new` and can overflow in debug
// (panic) or wrap in release. Prefer usize arithmetic for allocation.
// Issue: `new`/`get`/`set` use `u32` for indices while Rust slices use `usize`;
// this forces casts and limits max dimension to u32::MAX.
// Issue: `print`/`get`/`set` take `&Matrix` as an explicit arg (C-style) rather
// than `&self`/`&mut self`; idiomatic Rust would be methods, but naming scheme kept.
// Issue: no `from_vec(rows, cols, data)` constructor with a length check yet (1.2).
// Issue: Matrix stores f64; the roadmap targets f32. Switching later will touch all APIs.

#[test]
#[should_panic]
fn test_desynced_data_len_panics_on_get() {
    // rows/cols say 2x3 (valid index 1,1 => flat 4) but data only has 1 element.
    // This currently panics (Vec OOB), not with our matrix bounds message.
    let mut m = Matrix::new(2, 3, 0.0);
    m.data = vec![1.0];
    let _ = Matrix::get(1, 1, &m);
}

#[test]
fn test_index_flattening_is_row_major() {
    // row 1, col 2 in a 2x3 => 1*3+2 = 5
    let m = {
        let mut m = Matrix::new(2, 3, 0.0);
        m.data = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
        m
    };
    assert!(m.data[Matrix::index(1, 2, &m)] == 60.0);
    assert!(m.data[Matrix::index(0, 0, &m)] == 10.0);
}

#[test]
fn test_new_1x1() {
    let m = Matrix::new(1, 1, 42.0);
    assert!(Matrix::get(0, 0, &m) == 42.0);
}
