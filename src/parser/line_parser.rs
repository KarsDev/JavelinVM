use crate::Bytecode;
use crate::opcodes::opcodes::{Opcode, get_opcode_by_name};

pub fn compile_line(line: &str, bytecode: &mut Bytecode) {
    let mut tokens: Vec<String> = line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if tokens.is_empty() || tokens[0].trim().is_empty() {
        return;
    }

    let instruction_option = get_opcode_by_name(tokens[0].as_str());
    assert!(
        instruction_option.is_some(),
        "Invalid instruction: {}",
        tokens[0]
    );
    let instruction = instruction_option.unwrap();

    tokens.remove(0);

    handle_instruction(&instruction, &tokens, bytecode);
}

fn handle_instruction(instruction: &Opcode, tokens: &Vec<String>, bytecode: &mut Bytecode) {
    match instruction {
        Opcode::Push => handle_push(tokens, bytecode),
        Opcode::Dup => handle_dup(tokens, bytecode),
        Opcode::Swap => handle_swap(tokens, bytecode),
        Opcode::Load => handle_load(tokens, bytecode),
        Opcode::Store => handle_store(tokens, bytecode),
        Opcode::Add => handle_add(tokens, bytecode),
        Opcode::Sub => handle_sub(tokens, bytecode),
        Opcode::Mul => handle_mul(tokens, bytecode),
        Opcode::Div => handle_div(tokens, bytecode),
        Opcode::Eq => handle_eq(tokens, bytecode),
        Opcode::Neq => handle_neq(tokens, bytecode),
        Opcode::Gt => handle_gt(tokens, bytecode),
        Opcode::Lt => handle_lt(tokens, bytecode),
        Opcode::Jmp => handle_jmp(tokens, bytecode),
        Opcode::JIZ => handle_jiz(tokens, bytecode),
        Opcode::NativeCall => handle_nativecall(tokens, bytecode),
        Opcode::Halt => handle_halt(tokens, bytecode),
    }
}

fn handle_push(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_dup(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_swap(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_load(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_store(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_add(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_sub(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_mul(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_div(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_eq(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_neq(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_gt(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_lt(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_jmp(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_jiz(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}

fn handle_nativecall(tokens: &Vec<String>, bytecode: &mut Bytecode) {
}

fn handle_halt(tokens: &Vec<String>, bytecode: &mut Vec<u8>) {
}