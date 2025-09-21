use crate::compiler::line_parser::compile_line;

pub struct Compiler {
    code: Vec<String>,
    pub bytecode: Vec<u8>,
}

impl Compiler {
    pub fn new(code: Vec<String>) -> Compiler {
        Compiler {
            code,
            bytecode: Vec::new(),
        }
    }

    pub(crate) fn compiler(&mut self) {
        for line in &self.code {
            compile_line(line, &mut self.bytecode);
        }
    }
}