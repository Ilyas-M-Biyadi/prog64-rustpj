//! Integration tests for the LGP modules (`lgp_instruction`, `lgp_program`, `mutation`).

use env::{
    lgp_instruction::{Instruction, NB_INSTRUCTIONS, NB_MUTATED_BITS},
    lgp_program::Program,
    pcgrng::PCGRng,
};
use std::cmp::Reverse;

/// Tests encoding, decoding and executing a 7-instruction program.
#[test]
fn test_encode_decode_execute() {
    let instructions = vec![
        Instruction::new(0, 1, 2, 3), // R1 = R2 + R3 = 12
        Instruction::new(2, 0, 1, 4), // R0 = R1 * R4 = 36
        Instruction::new(1, 0, 0, 2), // R0 = R0 - R2 = 26
        Instruction::new(3, 1, 0, 3), // R1 = R0 / R3 = 13
        Instruction::new(0, 0, 0, 1), // R0 = R0 + R1 = 39
        Instruction::new(1, 1, 1, 4), // R1 = R1 - R4 = 10
        Instruction::new(3, 1, 1, 5), // R1 = R1 / R5 = 0 (division by zero)
    ];

    let mut program = Program::new(instructions);
    let mut registers_before = [0.0, 0.0, 10.0, 2.0, 3.0, 0.0];
    program.execute(&mut registers_before);

    program.encode();
    program.decode();
    let mut registers_after = [0.0, 0.0, 10.0, 2.0, 3.0, 0.0];
    program.execute(&mut registers_after);

    assert_eq!(registers_before, [39.0, 0.0, 10.0, 2.0, 3.0, 0.0]);
    assert_eq!(registers_before, registers_after);

    println!("Test passed: encode, decode and execute work together.\n");
}

/// Tests cloning, mutating and decoding a program.
#[test]
fn test_mutate_decode_execute() {
    let mut rng_programs = PCGRng::seed(1);
    let mut rng_mut = PCGRng::seed(42);

    let mut program = Program::new_u64(&mut rng_programs);
    program.decode();
    let before = program.get_64b();

    let mut mutated = program.clone();
    mutated.mutate(&mut rng_mut);
    mutated.decode();
    let after = mutated.get_64b();

    let diff = before ^ after;
    assert_ne!(before, after);
    assert!(diff.count_ones() >= 1 && diff.count_ones() <= NB_MUTATED_BITS as u32);
    assert_eq!(mutated.get_instr_len(), NB_INSTRUCTIONS as i32);

    println!("Test passed: mutate, decode and execute work together.\n");
}

/// Tests sorting, keeping best programs and mutating the rest of a population.
#[test]
fn test_population_selection_and_mutation() {
    let mut rng_programs = PCGRng::seed(1);
    let mut rnd_rng = PCGRng::seed(3);

    let mut programs: Vec<Program> = Vec::with_capacity(20);
    for i in 0..20 {
        let mut program = Program::new_u64(&mut rng_programs);
        program.decode();
        program.set_reward(i * 100);
        programs.push(program);
    }

    //Selecting best programs
    programs.sort_by_key(|p| Reverse(p.get_reward()));
    assert_eq!(programs[0].get_reward(), 1900);
    assert_eq!(programs[19].get_reward(), 0);

    //Keeping the 5 best
    let mut best_64b = Vec::with_capacity(5);
    for program in &programs[0..5] {
        best_64b.push(program.get_64b());
    }

    //Mutating the rest
    for i in 5..20 {
        let rand_ind = (rnd_rng.next_u32() % 5) as usize;
        programs[i] = programs[rand_ind].clone();
        programs[i].mutate(&mut rng_programs);
        programs[i].decode();
    }

    for i in 0..5 {
        assert_eq!(programs[i].get_64b(), best_64b[i]);
    }

    for program in &programs[5..20] {
        assert_eq!(program.get_instr_len(), NB_INSTRUCTIONS as i32);
    }

    println!("Test passed: population selection and mutation work correctly.\n");
}
