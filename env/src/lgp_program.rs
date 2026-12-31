//! 64-bit encoded LGP program definition, encoding, decoding and execution.
//!
//! A [`Program`] stores its 64-bit value ([`NB_INSTRUCTIONS`] instructions of
//! [`INSTRUCTION_SIZE`] bits), the decoded [`Instruction`] vector, and its total reward.

use rand::Rng;

use crate::{
    lgp_instruction::{INSTRUCTION_SIZE, Instruction, NB_INSTRUCTIONS, REGISTERS_NUMBER},
    mutation,
    pcgrng::PCGRng,
};

/// 64-bit LGP program.
///
/// # Example
///
/// ```
/// use env::lgp_instruction::NB_INSTRUCTIONS;
/// use env::lgp_program::Program;
/// use env::pcgrng::PCGRng;
///
/// let mut rng = PCGRng::seed(0);
/// let mut prog = Program::new_u64(&mut rng);
/// prog.decode();
/// assert_eq!(prog.get_instr_len(), NB_INSTRUCTIONS as i32);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    program_64b: u64,
    instructions: Vec<Instruction>,
    total_reward: i32,
}

impl Program {
    /// Creates a program from an existing [`Instruction`] vector.
    ///
    /// `program_64b` and `total_reward` are set to 0.
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Program {
            program_64b: 0_u64,
            instructions,
            total_reward: 0_i32,
        }
    }

    /// Creates a program with [`NB_INSTRUCTIONS`] random instructions.
    pub fn new_random(rng: &mut PCGRng) -> Self {
        let mut instructions = Vec::with_capacity(NB_INSTRUCTIONS as usize);
        for _ in 0..NB_INSTRUCTIONS {
            instructions.push(Instruction::new_random(rng));
        }
        Program {
            program_64b: 0_u64,
            instructions,
            total_reward: 0_i32,
        }
    }

    /// Creates a program with a random 64-bit value using `rng`.
    ///
    /// The instructions vector starts empty, so call [`Program::decode`]
    /// before executing the program.
    pub fn new_u64(rng: &mut PCGRng) -> Self {
        Program {
            program_64b: rng.next_u64(),
            instructions: Vec::with_capacity(NB_INSTRUCTIONS as usize),
            total_reward: 0_i32,
        }
    }

    /// Returns the 64-bit value of the program.
    pub fn get_64b(&self) -> u64 {
        self.program_64b
    }

    /// Returns the total reward.
    pub fn get_reward(&self) -> i32 {
        self.total_reward
    }

    /// Sets the total reward.
    pub fn set_reward(&mut self, v: i32) {
        self.total_reward = v;
    }

    /// Returns the number of decoded instructions.
    pub fn get_instr_len(&self) -> i32 {
        self.instructions.len() as i32
    }

    /// Encodes the instructions into `program_64b`.
    pub fn encode(&mut self) -> &mut Self {
        for (i, instruction) in self.instructions.iter().enumerate() {
            self.program_64b |=
                instruction.encode() << (64 - ((i + 1) * INSTRUCTION_SIZE as usize));
        }

        self
    }

    /// Decodes [`NB_INSTRUCTIONS`] instructions from `program_64b` (MSB to LSB)
    /// and replaces the current instructions vector.
    pub fn decode(&mut self) -> &mut Self {
        self.instructions.clear();
        for i in 0..NB_INSTRUCTIONS {
            let instruction_encoded = (self.program_64b >> (64 - ((i + 1) * INSTRUCTION_SIZE)))
                & ((1 << INSTRUCTION_SIZE) - 1);
            self.instructions
                .push(Instruction::decode(instruction_encoded));
        }

        self
    }

    /// Runs all decoded instructions one by one on the registers `_r`.
    pub fn execute(&self, _r: &mut [f32; REGISTERS_NUMBER as usize]) {
        for instruction in &self.instructions {
            instruction.execute(_r);
        }
    }

    /// Prints all instructions to stdout and returns them as a String.
    pub fn display(&self) -> String {
        let mut s = String::new();
        for (i, instruction) in self.instructions.iter().enumerate() {
            println!("Instruction {}: ", i);
            s.push_str(&format!("Instruction {}: {}\n", i, instruction.display()));
        }
        s
    }

    /// Mutates `program_64b` using a XOR mask from [`mutation::gen_mask`].
    ///
    /// Need to call [`Program::decode`] again to update the instructions vector.
    pub fn mutate(&mut self, rng: &mut PCGRng) -> &mut Self {
        self.program_64b ^= mutation::gen_mask(rng);

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_program_new_random_encode_decode() {
        let mut rng = PCGRng::seed(0);
        let mut program = Program::new_random(&mut rng);
        let original = program.instructions.clone();

        program.encode();
        program.decode();
        assert_eq!(original, program.instructions);

        println!("Test passed: Program::new_random and decode works correctly.\n");
    }

    #[test]
    fn test_program_new_u64_decode_encode() {
        let mut rng = PCGRng::seed(0);
        let mut program = Program::new_u64(&mut rng);

        assert_eq!(program.instructions.len(), 0);

        program.decode();
        assert_eq!(program.instructions.len(), NB_INSTRUCTIONS as usize);
        let decoded_instructions = program.instructions.clone();

        program.encode();
        let reencoded = program.get_64b();
        program.decode();
        assert_eq!(decoded_instructions, program.instructions);

        program.encode();
        assert_eq!(reencoded, program.get_64b());

        println!("Test passed: Program::new_u64 decode/encode works correctly.");
    }

    #[test]
    fn test_program_execute() {
        let mut registers = [0.0; REGISTERS_NUMBER as usize];

        registers[0] = 6.0;
        registers[1] = 1.0;
        registers[2] = 2.0;
        registers[3] = 3.0;
        registers[4] = 4.0;
        registers[5] = 5.0;

        let instructions = vec![
            Instruction::new(0, 1, 2, 3), // R1 = R2 + R3 = 2 + 3 = 5
            Instruction::new(1, 2, 1, 4), // R2 = R1 - R4 = 5 - 4 = 1
            Instruction::new(2, 3, 2, 5), // R3 = R2 * R5 = 1 * 5 = 5
            Instruction::new(3, 4, 3, 3), // R4 = R3 / R3 = 5 / 5 = 1
            Instruction::new(0, 5, 4, 2), // R5 = R4 + R2 = 1 + 1 = 2
            Instruction::new(1, 5, 5, 4), // R5 = R5 - R4 = 2 - 1 = 1
            Instruction::new(2, 4, 2, 5), // R4 = R2 * R5 = 1 * 1 = 1
            Instruction::new(3, 2, 0, 1), // R2 = R0 / R1 = 6 / 5 = 1.2
            Instruction::new(0, 0, 1, 0), // R0 = R1 + R0 = 5 + 6 = 11
        ];

        let program = Program::new(instructions);

        program.execute(&mut registers);

        assert_eq!(registers, [11.0, 5.0, 1.2, 5.0, 1.0, 1.0]);

        println!("Test passed: Program::execute works correctly.\n");
    }

    #[test]
    fn test_program_mutate() {
        use crate::lgp_instruction::NB_MUTATED_BITS;

        let mut rng_prog = PCGRng::seed(0);
        let mut program = Program::new_u64(&mut rng_prog);
        let before = program.get_64b();

        let mut rng_mut = PCGRng::seed(42);
        program.mutate(&mut rng_mut);
        let after = program.get_64b();

        let diff = before ^ after;
        assert_ne!(before, after);
        assert!(diff.count_ones() >= 1 && diff.count_ones() <= NB_MUTATED_BITS as u32);

        println!("Test passed: Program::mutate works correctly\n");
    }

    #[test]
    fn test_program_display() {
        let instructions = vec![Instruction::new(0, 1, 2, 3), Instruction::new(2, 0, 1, 4)];
        let program = Program::new(instructions);

        assert_eq!(
            program.display(),
            "Instruction 0: R[1] = R[2] + R[3]\nInstruction 1: R[0] = R[1] x R[4]\n"
        );
    }
}
