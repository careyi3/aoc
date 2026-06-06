pub type Op = fn(&mut [i32], i32, i32, i32);

const OPS: &[(&str, Op)] = &[
    ("addr", |r, a, b, c| {
        r[c as usize] = r[a as usize] + r[b as usize]
    }),
    ("addi", |r, a, b, c| r[c as usize] = r[a as usize] + b),
    ("mulr", |r, a, b, c| {
        r[c as usize] = r[a as usize] * r[b as usize]
    }),
    ("muli", |r, a, b, c| r[c as usize] = r[a as usize] * b),
    ("banr", |r, a, b, c| {
        r[c as usize] = r[a as usize] & r[b as usize]
    }),
    ("bani", |r, a, b, c| r[c as usize] = r[a as usize] & b),
    ("borr", |r, a, b, c| {
        r[c as usize] = r[a as usize] | r[b as usize]
    }),
    ("bori", |r, a, b, c| r[c as usize] = r[a as usize] | b),
    ("setr", |r, a, _, c| r[c as usize] = r[a as usize]),
    ("seti", |r, a, _, c| r[c as usize] = a),
    ("gtir", |r, a, b, c| {
        r[c as usize] = (a > r[b as usize]) as i32
    }),
    ("gtri", |r, a, b, c| {
        r[c as usize] = (r[a as usize] > b) as i32
    }),
    ("gtrr", |r, a, b, c| {
        r[c as usize] = (r[a as usize] > r[b as usize]) as i32
    }),
    ("eqir", |r, a, b, c| {
        r[c as usize] = (a == r[b as usize]) as i32
    }),
    ("eqri", |r, a, b, c| {
        r[c as usize] = (r[a as usize] == b) as i32
    }),
    ("eqrr", |r, a, b, c| {
        r[c as usize] = (r[a as usize] == r[b as usize]) as i32
    }),
];

pub struct Computer {
    registers: Vec<i32>,
    instruction_pointer: usize,
    ip_bound_register: Option<usize>,
    instructions: Vec<String>,
}

impl Computer {
    pub fn new(num_registers: usize) -> Self {
        Self {
            registers: vec![0; num_registers],
            instruction_pointer: 0,
            ip_bound_register: None,
            instructions: vec![],
        }
    }

    pub fn with_registers(regs: &[i32]) -> Self {
        Self {
            registers: regs.to_vec(),
            instruction_pointer: 0,
            ip_bound_register: None,
            instructions: vec![],
        }
    }

    pub fn registers(&self) -> &[i32] {
        &self.registers
    }

    pub fn execute(&mut self, op: &str, a: i32, b: i32, c: i32) {
        let f = OPS.iter().find(|(n, _)| *n == op).expect("unknown op").1;
        f(&mut self.registers, a, b, c);
    }

    pub fn add_instruction(&mut self, instruction: String) {
        self.instructions.push(instruction);
    }

    pub fn run(&mut self) {
        while self.step() {}
    }

    pub fn step(&mut self) -> bool {
        if self.instruction_pointer >= self.instructions.len() {
            return false;
        }
        let (op, a, b, c) = Self::parse_instruction(&self.instructions[self.instruction_pointer]);
        if let Some(idx) = self.ip_bound_register {
            self.registers[idx] = self.instruction_pointer as i32;
        }
        self.execute(&op, a, b, c);
        if let Some(idx) = self.ip_bound_register {
            self.instruction_pointer = self.registers[idx] as usize;
        }
        self.instruction_pointer += 1;
        true
    }

    pub fn instruction_pointer(&self) -> usize {
        self.instruction_pointer
    }

    pub fn op_names() -> impl Iterator<Item = &'static str> {
        OPS.iter().map(|(n, _)| *n)
    }

    pub fn set_ip_register(&mut self, index: usize) {
        self.ip_bound_register = Some(index);
    }

    fn parse_instruction(instruction: &str) -> (String, i32, i32, i32) {
        let tokens: Vec<&str> = instruction.split(" ").collect();
        (
            tokens[0].to_string(),
            tokens[1].parse().unwrap(),
            tokens[2].parse().unwrap(),
            tokens[3].parse().unwrap(),
        )
    }
}
