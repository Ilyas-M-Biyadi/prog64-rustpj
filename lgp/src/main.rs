//! Point d'entrée de l'évolution par programmation génétique linéaire (LGP) sur CartPole.
//!
//! À chaque epoch (parmi [`EPOCHS`]) :
//! 1. tous les programmes de la population sont évalués sur le même épisode [`CartPole`] ;
//! 2. la population est triée par récompense décroissante ;
//! 3. les 10 meilleurs programmes sont conservés et servent de parents
//!    clonés puis mutés pour régénérer le reste de la population.

//use rand::Rng;
//use std::cmp::Reverse;
//use std::time::Instant;

use env::{
    pcgrng::PCGRng, train::EPOCHS,
    /*Environment, /*State, */ cartpole::CartPole, lgp_instruction::REGISTERS_NUMBER,
    lgp_program::Program, lgp_instruction::Instruction,*/
    train::train,
};

/// Nombre total de générations (epochs) exécutées par la boucle d'évolution.
//pub const EPOCHS: i32 = 50;
/// Lance l'entraînement évolutionnaire d'une population de programmes LGP sur CartPole
/// et affiche les statistiques de chaque epoch.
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
