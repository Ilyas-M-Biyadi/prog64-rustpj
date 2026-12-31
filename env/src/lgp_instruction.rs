//! LGP instruction definition, encoding, decoding and execution.
//!
//! Each [`Instruction`] is encoded on [`INSTRUCTION_SIZE`] bits (9 bits):
//! - `opcode`: [`OPCODE_SIZE`] bits (2 bits): +, -, x, /
//! - `result`: [`RESULT_SIZE`] bit (1 bit): destination register (R[0] or R[1])
//! - `operand1`: [`OPERAND_SIZE`] bits (3 bits): first source register (R[0..6])
//! - `operand2`: [`OPERAND_SIZE`] bits (3 bits): second source register (R[0..6])

use rand::Rng;

use crate::pcgrng::PCGRng;

/// Number of bits for the opcode.
pub const OPCODE_SIZE: u64 = 2;
/// Number of bits for the result register index.
pub const RESULT_SIZE: u64 = 1;
/// Number of bits for each operand register index.
pub const OPERAND_SIZE: u64 = 3;
/// Total size of an encoded instruction in bits (2 + 1 + 2 * 3 = 9 bits).
pub const INSTRUCTION_SIZE: u64 = OPCODE_SIZE + RESULT_SIZE + 2 * OPERAND_SIZE;

/// Total number of supported operations (+, -, *, /).
/// When changing this number you need to add or delet operations, chage execute and display functions (in this file only) to take into account the cheages
pub const OPERATIONS_NUMBER: u64 = 4;
/// Total number of registers (R[0], R[1] for work and R[2..6] for inputs).
/// Changing this needs you to reconsider the declaration of registers in the train function in env/src/train.rs.
pub const REGISTERS_NUMBER: u64 = 6;
/// Number of read-only input registers (I0..I3, stored in R[2..6]).
pub const INPUT_REGISTERS_NUMBER: u64 = 4;

/// Bitmask to extract the opcode (2 bits).
pub const OPCODE_MASK: u64 = (1 << OPCODE_SIZE) - 1;
/// Bitmask to extract the result register (1 bit).
pub const RESULT_MASK: u64 = (1 << RESULT_SIZE) - 1;
/// Bitmask to extract an operand (3 bits).
pub const OPERAND_MASK: u64 = (1 << OPERAND_SIZE) - 1;

/// Number of instructions that fit in a 64-bit program (64 / 9 = 7).
pub const NB_INSTRUCTIONS: u64 = 64 / INSTRUCTION_SIZE;

/// Max number of bits set to 1 in the mutation mask from [`crate::mutation::gen_mask`].
pub const NB_MUTATED_BITS: i8 = 2;

enum _Opcode {
    Add = 0,
    Sub = 1,
    Mul = 2,
    Div = 3,
}

/// Basic LGP instruction of the form `R[result] = R[operand1] op R[operand2]`.
///
/// # Example
///
/// ```
/// use env::lgp_instruction::{Instruction, REGISTERS_NUMBER};
///
/// let instr = Instruction::new(0, 1, 2, 3); // R[1] = R[2] + R[3]
/// let mut reg = [0.0; REGISTERS_NUMBER as usize];
/// reg[2] = 4.0;
/// reg[3] = 2.5;
/// instr.execute(&mut reg);
/// assert_eq!(reg[1], 6.5);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Instruction {
    opcode: u8,   //2bits
    result: u8,   //1bit
    operand1: u8, //3bits
    operand2: u8, //3bits
}

impl Instruction {
    /// Creates a new instruction from its four fields.
    ///
    /// - `opcode`: 0 (+), 1 (-), 2 (*), 3 (/)
    /// - `result`: destination register index
    /// - `operand1`, `operand2`: source register indices (< REGISTERS_NUMBER)
    pub fn new(opcode: u8, result: u8, operand1: u8, operand2: u8) -> Self {
        Instruction {
            opcode,
            result,
            operand1,
            operand2,
        }
    }

    /// Generates a valid random instruction using `rng`.
    pub fn new_random(rng: &mut PCGRng) -> Self {
        Instruction {
            opcode: (rng.next_u64() % OPERATIONS_NUMBER) as u8,
            result: (rng.next_u64() % (REGISTERS_NUMBER - INPUT_REGISTERS_NUMBER)) as u8,
            operand1: (rng.next_u64() % REGISTERS_NUMBER) as u8,
            operand2: (rng.next_u64() % REGISTERS_NUMBER) as u8,
        }
    }

    /// Generates a raw random 64-bit integer using `rng`.
    pub fn new_random_u64(rng: &mut PCGRng) -> u64 {
        rng.next_u64()
    }

    /// Returns the opcode.
    pub fn get_opcode(&self) -> u8 {
        self.opcode
    }

    /// Returns the result register index.
    pub fn get_result(&self) -> u8 {
        self.result
    }

    /// Returns the first operand register index.
    pub fn get_operand1(&self) -> u8 {
        self.operand1
    }

    /// Returns the second operand register index.
    pub fn get_operand2(&self) -> u8 {
        self.operand2
    }

    /// Encodes the instruction into the lower [`INSTRUCTION_SIZE`] bits of a `u64`.
    pub fn encode(&self) -> u64 {
        (self.opcode as u64) << (INSTRUCTION_SIZE - OPCODE_SIZE)
            | (self.result as u64) << (INSTRUCTION_SIZE - OPCODE_SIZE - RESULT_SIZE)
            | (self.operand1 as u64)
                << (INSTRUCTION_SIZE - OPCODE_SIZE - RESULT_SIZE - OPERAND_SIZE)
            | (self.operand2 as u64)
    }

    /// Decodes an [`Instruction`] from the lower [`INSTRUCTION_SIZE`] bits of `encoded`.
    ///
    /// Operand indices are kept in `0..REGISTERS_NUMBER` using modulo.
    pub fn decode(encoded: u64) -> Self {
        let opcode = ((encoded >> (INSTRUCTION_SIZE - OPCODE_SIZE)) & OPCODE_MASK) as u8;
        let result =
            ((encoded >> (INSTRUCTION_SIZE - OPCODE_SIZE - RESULT_SIZE)) & RESULT_MASK) as u8;
        let operand1 = (((encoded
            >> (INSTRUCTION_SIZE - OPCODE_SIZE - RESULT_SIZE - OPERAND_SIZE))
            & OPERAND_MASK)
            % REGISTERS_NUMBER) as u8;
        let operand2 = ((encoded & OPERAND_MASK) % REGISTERS_NUMBER) as u8;
        Instruction {
            opcode,
            result,
            operand1,
            operand2,
        }
    }

    /// Runs the instruction on the registers `_r` and writes the result in `_r[result]`.
    ///
    /// Division by 0.0 is protected and returns 0.0.
    ///
    /// # Panics
    ///
    /// Panics if `opcode` is not in `0..=3` or if a register index is out of bounds.
    pub fn execute(&self, _r: &mut [f32; REGISTERS_NUMBER as usize]) {
        _r[self.result as usize] = match self.opcode {
            0 => _r[self.operand1 as usize] + _r[self.operand2 as usize], // Add
            1 => _r[self.operand1 as usize] - _r[self.operand2 as usize], // Sub
            2 => _r[self.operand1 as usize] * _r[self.operand2 as usize], // Mul
            3 => {
                if _r[self.operand2 as usize] != 0.0 {
                    _r[self.operand1 as usize] / _r[self.operand2 as usize] // Div
                } else {
                    0.0
                }
            }
            _ => panic!("Invalid opcode"),
        }
    }

    /// Prints the instruction to stdout as `R[res] = R[op1] op R[op2]`
    /// and returns it as a [`String`].
    pub fn display(&self) -> String {
        let op = match self.opcode {
            0 => "+",
            1 => "-",
            2 => "x",
            3 => "/",
            _ => "Invalid opcode",
        };

        let s = format!(
            "R[{}] = R[{}] {} R[{}]",
            self.result, self.operand1, op, self.operand2
        );
        println!("{}", s);

        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instruction_encode_decode() {
        let instruction = Instruction::new(2, 1, 3, 4);
        let encoded = instruction.encode();
        let decoded = Instruction::decode(encoded);
        assert_eq!(instruction.opcode, decoded.opcode);
        assert_eq!(instruction.result, decoded.result);
        assert_eq!(instruction.operand1, decoded.operand1);
        assert_eq!(instruction.operand2, decoded.operand2);

        assert_eq!(encoded, 0b101011100);

        println!("Test passed: Instruction encode/decode works correctly.\n");
    }

    #[test]
    fn test_instruction_execute() {
        let mut registers = [0.0; REGISTERS_NUMBER as usize];
        registers[2] = 5.0;
        registers[3] = 3.0;

        let instruction = Instruction::new(0, 1, 2, 3); // R1 = R2 + R3
        instruction.execute(&mut registers);
        assert_eq!(registers[1], 8.0);

        let instruction = Instruction::new(1, 1, 2, 3); // R1 = R2 - R3
        instruction.execute(&mut registers);
        assert_eq!(registers[1], 2.0);

        let instruction = Instruction::new(2, 1, 2, 3); // R1 = R2 * R3
        instruction.execute(&mut registers);
        assert_eq!(registers[1], 15.0);

        let instruction = Instruction::new(3, 1, 2, 3); // R1 = R2 / R3
        instruction.execute(&mut registers);
        assert_eq!(registers[1], 5.0 / 3.0);

        let instruction = Instruction::new(3, 1, 2, 4); // R1 = R2 / R4 (division by zero)
        instruction.execute(&mut registers);
        assert_eq!(registers[1], 0.0);

        println!("Test passed: Instruction execute works correctly.\n");
    }

    #[test]
    fn test_instruction_display() {
        let instruction = Instruction::new(0, 1, 2, 3);
        instruction.display(); // Should print: R[1] = R[2] + R[3]
        assert_eq!(instruction.display(), "R[1] = R[2] + R[3]");
        println!("Test passed: Instruction display works correctly.\n");
    }
}
