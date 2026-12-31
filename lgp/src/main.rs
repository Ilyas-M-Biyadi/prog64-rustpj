//! Binary entry point for Linear Genetic Programming (LGP) training on CartPole.
//!
//! Initializes deterministic [`PCGRng`] instances, runs evolutionary training
//! via [`train`] for [`EPOCHS`] generations, and displays the best evolved program.

//use rand::Rng;
//use std::cmp::Reverse;
//use std::time::Instant;

use env::{
    pcgrng::PCGRng, train::EPOCHS,
    /*Environment, /*State, */ cartpole::CartPole, lgp_instruction::REGISTERS_NUMBER,
    lgp_program::Program, lgp_instruction::Instruction,*/
    train::train,
};

/// Seeds the RNGs, launches the LGP training loop on CartPole,
/// and prints the best resulting program.
fn main() {
    let mut rng = PCGRng::seed(157637265);
    let mut rng_programs = PCGRng::seed(21653536);
    let mut rng_steps = PCGRng::seed(273766);
    let mut rnd_rng = PCGRng::seed(36363637266);

    let program = train(
        &mut rng,
        &mut rng_programs,
        &mut rng_steps,
        &mut rnd_rng,
        EPOCHS,
    );

    program.display();
}
