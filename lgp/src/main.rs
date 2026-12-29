use std::cmp::Reverse;
use std::time::Instant;
use rand::Rng;

use env::{/*State, */cartpole::CartPole, Environment, pcgrng::PCGRng, lgp_instruction::REGISTERS_NUMBER, lgp_program::Program};

pub const EPOCHS: i32 = 50;

fn main() {
    const NB_PROGRAMS: usize = 100;
    let mut rng = PCGRng::seed(0);
    let mut rng_programs = PCGRng::seed(1);
    let mut rng_steps = PCGRng::seed(2);
    let mut rnd_rng = PCGRng::seed(3);
    //let mut reg : [[f32; REGISTERS_NUMBER as usize]; NB_PROGRAMS as usize] = [[0.0; REGISTERS_NUMBER as usize]; NB_PROGRAMS as usize];  //registers R0: result, R1, R2, R3  // R4, R5 input registers I0, I1, I2, I3
    let mut reg : [f32; REGISTERS_NUMBER as usize] = [0.0; REGISTERS_NUMBER as usize];  //registers R0: result, R1, R2, R3  // R4, R5 input registers I0, I1, I2, I3
    

    let mut programs: Vec<Program> = Vec::with_capacity(NB_PROGRAMS);


    /*for i in 0..NB_PROGRAMS as usize {
        for j in 2..REGISTERS_NUMBER as usize {
            reg[i][j] = j as f32;
        }
    }*/

    for _i in 0..NB_PROGRAMS {
        programs.push(Program::new_u64(&mut rng_programs));
    }
    
    for epochs in 0..EPOCHS {
        let start = Instant::now();
        let mut nb_att = 0;

        let epoch_seed = rng.next_u64() as u64;
        for iter in 0..NB_PROGRAMS {
            programs[iter].decode();
            let mut env = CartPole::default();
            let mut total_reward : i32 = 0;
            let mut env_rng = PCGRng::seed(epoch_seed);
            
            let state = env.reset(&mut env_rng);
            reg[0] = 0.0;
            reg[1] = 0.0;
            reg[2] = state[0];
            reg[3] = state[1];
            reg[4] = state[2];
            reg[5] = state[3];


            loop {

                programs[iter].execute(&mut reg);
                
                let action = reg[0];
                let (state, reward, done) = env.step(action, &mut rng_steps);

                reg[2] = state[0];
                reg[3] = state[1];
                reg[4] = state[2];
                reg[5] = state[3];

                total_reward += reward as i32;

                if done {
                    programs[iter].set_reward(total_reward);
                    if total_reward ==50000 {
                        nb_att += 1;
                    }

                    break;
                }
                    
            }

        }
        let duration = start.elapsed();
        println!("Epoch {}", epochs);
        println!("Nombre de programmes ayant atteint le maximum de récompense : {}", nb_att);
        println!("Temps d'exécution : {:?}", duration);
        programs.sort_by_key(|p| Reverse(p.get_reward()));
        println!("Best reward: {}", programs[0].get_reward());
        for _i in 10..NB_PROGRAMS {
            let rand_ind=(rnd_rng.next_u32() % 10) as usize;
            programs[_i]=programs[rand_ind].clone();
            programs[_i].mutate(&mut rng_programs);
        }

        for _i in 0..NB_PROGRAMS {
            programs[_i].set_reward(0);
        }
        
    }
    
}
