use super::*;

#[test]
fn backward_euler_looks_back_one_state() {
    // h = 0.5 so 1/h is a power of two and the equality is exact.
    let k = BackwardEuler.coefficients(0.5);
    assert_eq!(
        k,
        Coefficients {
            a0: 2.0,
            a1: -2.0,
            a2: 0.0,
            b1: 0.0
        }
    );
}

#[test]
fn trapezoidal_also_keeps_the_previous_rate() {
    let k = Trapezoidal.coefficients(0.5);
    assert_eq!(
        k,
        Coefficients {
            a0: 4.0,
            a1: -4.0,
            a2: 0.0,
            b1: 1.0
        }
    );
}

#[test]
fn the_new_state_weighs_more_as_the_step_shrinks() {
    // a0 multiplies `q_n`, so it is the companion's conductance: halving the
    // step doubles it. This is why a small `h` makes a stiff matrix.
    let coarse = BackwardEuler.coefficients(1.0).a0;
    let fine = BackwardEuler.coefficients(0.5).a0;
    assert_eq!(fine, 2.0 * coarse);
}
