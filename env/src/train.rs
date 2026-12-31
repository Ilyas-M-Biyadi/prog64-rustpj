//! Evolutionary training module for Linear Genetic Programming (LGP) on CartPole.
//!
//! This module implements the main training loop that evolves a population of
//! [`Program`] instances across multiple generations using elitist selection
//! and mutation.

//! Entry point for Linear Genetic Programming (LGP) evolution on CartPole.
//!
//! At each epoch (out of [`EPOCHS`]):
//! 1. all programs in the population are evaluated on the same [`CartPole`] episode;
//! 2. the population is sorted by descending reward;
//! 3. the top 10 programs are kept and serve as parents,
//!    cloned and mutated to regenerate the rest of the population.

use rand::Rng;
use std::cmp::Reverse;
use std::time::Instant;

use crate::{
    Environment, /*State, */ cartpole::CartPole, lgp_instruction::REGISTERS_NUMBER,
    lgp_program::Program, pcgrng::PCGRng,
};

/// Default total number of generations (epochs) executed by the evolution loop.
pub const EPOCHS: i32 = 800;

/// Runs the evolutionary training of an LGP program population on [`CartPole`]
/// and prints per-epoch performance statistics.
///
/// At each epoch:
/// 1. All programs in the population (100 individuals) are decoded and evaluated
///    on a [`CartPole`] episode initialized with the same epoch seed.
/// 2. The population is sorted by descending total reward.
/// 3. The top 10 programs are preserved (elitism) and randomly cloned and mutated
///    to replace the remaining 90 programs.
///
/// # Arguments
///
/// * `rng` - RNG used to generate the shared environment reset seed for each epoch.
/// * `rng_programs` - RNG used to initialize and mutate [`Program`] instances.
/// * `rng_steps` - RNG passed to [`CartPole::step`] during episode execution.
/// * `rnd_rng` - RNG used to select parent indices among the top 10 programs.
/// * `epochs_nb` - Number of generations (epochs) to run.
///
/// # Returns
///
/// A clone of the highest-performing [`Program`] from the final epoch.
pub fn train(
    rng: &mut PCGRng,
    rng_programs: &mut PCGRng,
    mut rng_steps: &mut PCGRng,
    rnd_rng: &mut PCGRng,
    epochs_nb: i32,
) -> Program {
    const NB_PROGRAMS: usize = 100;
    //let mut reg : [[f32; REGISTERS_NUMBER as usize]; NB_PROGRAMS as usize] = [[0.0; REGISTERS_NUMBER as usize]; NB_PROGRAMS as usize];  //registers R0: result, R1, R2, R3  // R4, R5 input registers I0, I1, I2, I3
    let mut reg: [f32; REGISTERS_NUMBER as usize] = [0.0; REGISTERS_NUMBER as usize]; //registers R0: result, R1, R2, R3  // R4, R5 input registers I0, I1, I2, I3

    let mut programs: Vec<Program> = Vec::with_capacity(NB_PROGRAMS);

    /*for i in 0..NB_PROGRAMS as usize {
        for j in 2..REGISTERS_NUMBER as usize {
            reg[i][j] = j as f32;
        }
    }*/

    for _i in 0..NB_PROGRAMS {
        programs.push(Program::new_u64(rng_programs));
    }

    for epochs in 0..epochs_nb {
        let start = Instant::now();
        let mut nb_att = 0;

        let epoch_seed = rng.next_u64();
        for program in &mut programs {
            program.decode();
            let mut env = CartPole::default();
            let mut total_reward: i32 = 0;
            let mut env_rng = PCGRng::seed(epoch_seed);

            let state = env.reset(&mut env_rng);
            reg[0] = 0.0;
            reg[1] = 0.0;
            reg[2] = state[0];
            reg[3] = state[1];
            reg[4] = state[2];
            reg[5] = state[3];

            loop {
                program.execute(&mut reg);

                let action = reg[0];
                let (state, reward, done) = env.step(action, &mut rng_steps);

                reg[2] = state[0];
                reg[3] = state[1];
                reg[4] = state[2];
                reg[5] = state[3];

                total_reward += reward as i32;

                if done {
                    program.set_reward(total_reward);
                    if total_reward == 50000 {
                        nb_att += 1;
                    }

                    break;
                }
            }
        }
        let duration = start.elapsed();
        println!("Epoch {}", epochs);
        println!(
            "Nombre de programmes ayant atteint le maximum de récompense : {}",
            nb_att
        );
        println!("Temps d'exécution : {:?}", duration);
        programs.sort_by_key(|p| Reverse(p.get_reward()));
        println!("Best reward: {}", programs[0].get_reward());
        for _i in 10..NB_PROGRAMS {
            let rand_ind = (rnd_rng.next_u32() % 10) as usize;
            programs[_i] = programs[rand_ind].clone();
            programs[_i].mutate(rng_programs);
        }

        for program in &mut programs {
            program.set_reward(0);
        }
    }

    //programs[0].display();

    println!("Le meilleur programme: {}\n", programs[0].get_64b());

    programs[0].clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that [`train`] is fully deterministic when given identical RNG seeds.
    #[test]
    fn execute_determinism_test() {
        // Program 1
        let mut rng = PCGRng::seed(157637265);
        let mut rng_programs = PCGRng::seed(21653536);
        let mut rng_steps = PCGRng::seed(273766);
        let mut rnd_rng = PCGRng::seed(36363637266);

        let program1 = train(
            &mut rng,
            &mut rng_programs,
            &mut rng_steps,
            &mut rnd_rng,
            10,
        );

        // Program 2
        let mut rng = PCGRng::seed(157637265);
        let mut rng_programs = PCGRng::seed(21653536);
        let mut rng_steps = PCGRng::seed(273766);
        let mut rnd_rng = PCGRng::seed(36363637266);

        let program2 = train(
            &mut rng,
            &mut rng_programs,
            &mut rng_steps,
            &mut rnd_rng,
            10,
        );

        // Both runs must produce the exact same best program.
        assert_eq!(program1.get_64b(), program2.get_64b());
    }
}
