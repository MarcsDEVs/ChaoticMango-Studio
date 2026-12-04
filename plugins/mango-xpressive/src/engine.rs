// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Xpressive-style expression synth engine. Five bounded expressions are compiled to a small postfix
//! program: three wave tables and two output expressions. Evaluation is allocation-free and each
//! voice carries its own integrators, random state and one second of output history for `last()`.
//!
//! This is an original Rust implementation of the documented LMMS Xpressive behaviour; no LMMS
//! source, tables or presets are copied.

use serde::{Deserialize, Serialize};

pub const MAX_TEXT: usize = 2048;
const MAX_OPS: usize = 1024;
const MAX_DEPTH: i32 = 48;
const MAX_NEST: i32 = 32;
const MAX_INTEGRATORS: usize = 8;
const TABLE_LEN: usize = 4096;
const MAX_VOICES: usize = 8;
const GAIN: f32 = 0.5;
const RELEASE_TAIL: f32 = 14.0;
const SILENCE: f32 = 0.2;
const MAX_OUTPUT: f32 = 8.0;

/// The five persisted expression texts, in editor order.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Texts {
    pub w1: String,
    pub w2: String,
    pub w3: String,
    pub o1: String,
    pub o2: String,
}

impl Default for Texts {
    fn default() -> Self {
        Self {
            w1: "sinew(t)".to_string(),
            w2: "trianglew(t)".to_string(),
            w3: "saww(t)".to_string(),
            o1: "W1(integrate(f))*(0.7+0.3W2(3t))*2^(-1.5t)".to_string(),
            o2: "0.35*W3(integrate(f*1.005))*2^(-2t)".to_string(),
        }
    }
}

impl Texts {
    pub fn get(&self, index: usize) -> &str {
        match index {
            0 => &self.w1,
            1 => &self.w2,
            2 => &self.w3,
            3 => &self.o1,
            _ => &self.o2,
        }
    }

    pub fn set(&mut self, index: usize, text: String) {
        match index {
            0 => self.w1 = text,
            1 => self.w2 = text,
            2 => self.w3 = text,
            3 => self.o1 = text,
            _ => self.o2 = text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompileError {
    pub pos: usize,
    pub message: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    Wave,
    Output,
}

#[derive(Clone, Copy, Debug)]
enum Var {
    T,
    F,
    Rel,
    TRel,
    A1,
    A2,
    A3,
    Key,
    BNote,
    SRate,
    V,
    Tempo,
    Seed,
}

#[derive(Clone, Copy, Debug)]
enum Func {
    SineW,
    SquareW,
    TriangleW,
    SawW,
    MoogSawW,
    MoogW,
    ExpW,
    ExpNW,
    Cent,
    Semitone,
    Rand,
    RandV,
    RandSV,
    Last,
    Abs,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Exp,
    Ln,
    Log2,
    Log10,
    Logn,
    Pow,
    Sqrt,
    Min,
    Max,
    Floor,
    Ceil,
    Round,
    Trunc,
    Frac,
    Sgn,
    Mod,
    Clamp,
    Hypot,
    Sinc,
    Avg,
    Cot,
    Wave1,
    Wave2,
    Wave3,
}

impl Func {
    fn arity(self) -> u8 {
        match self {
            Func::Rand => 0,
            Func::RandV
            | Func::Last
            | Func::SineW
            | Func::SquareW
            | Func::TriangleW
            | Func::SawW
            | Func::MoogSawW
            | Func::MoogW
            | Func::ExpW
            | Func::ExpNW
            | Func::Cent
            | Func::Semitone
            | Func::Abs
            | Func::Sin
            | Func::Cos
            | Func::Tan
            | Func::Asin
            | Func::Acos
            | Func::Atan
            | Func::Sinh
            | Func::Cosh
            | Func::Tanh
            | Func::Asinh
            | Func::Acosh
            | Func::Atanh
            | Func::Exp
            | Func::Ln
            | Func::Log2
            | Func::Log10
            | Func::Sqrt
            | Func::Floor
            | Func::Ceil
            | Func::Round
            | Func::Trunc
            | Func::Frac
            | Func::Sgn
            | Func::Sinc
            | Func::Cot
            | Func::Wave1
            | Func::Wave2
            | Func::Wave3 => 1,
            Func::Atan2
            | Func::Logn
            | Func::Pow
            | Func::Min
            | Func::Max
            | Func::Mod
            | Func::Hypot
            | Func::Avg => 2,
            Func::Clamp => 3,
            Func::RandSV => 2,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Nop,
    Num(f32),
    Var(Var),
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    Call(Func),
    Integrate(u8),
}

#[derive(Clone)]
pub struct Program {
    ops: [Op; MAX_OPS],
    len: usize,
    pub integrators: usize,
}

impl Program {
    fn empty() -> Self {
        Self {
            ops: [Op::Nop; MAX_OPS],
            len: 0,
            integrators: 0,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.len > 0
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::empty()
    }
}

#[derive(Clone)]
pub struct WaveTable {
    pub data: [f32; TABLE_LEN],
    pub interpolate: bool,
}

impl Default for WaveTable {
    fn default() -> Self {
        let mut data = [0.0; TABLE_LEN];
        for (i, v) in data.iter_mut().enumerate() {
            *v = (std::f32::consts::TAU * i as f32 / TABLE_LEN as f32).sin();
        }
        Self {
            data,
            interpolate: false,
        }
    }
}

#[derive(Clone)]
pub struct CompiledSet {
    pub outputs: [Program; 2],
    pub tables: [WaveTable; 3],
}

impl Default for CompiledSet {
    fn default() -> Self {
        build(&Texts::default(), [0.0; 3], [false; 3]).0
    }
}

struct Compiler<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    prog: Program,
    depth: i32,
    max_depth: i32,
    integrates: u8,
    nest: i32,
    scope: Scope,
}

type PResult<T> = Result<T, CompileError>;

impl<'a> Compiler<'a> {
    fn new(src: &'a str, scope: Scope) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            prog: Program::empty(),
            depth: 0,
            max_depth: 0,
            integrates: 0,
            nest: 0,
            scope,
        }
    }

    fn error<T>(&self, message: &'static str) -> PResult<T> {
        Err(CompileError {
            pos: self.pos,
            message,
        })
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&byte) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, byte: u8) -> PResult<()> {
        if self.eat(byte) {
            Ok(())
        } else {
            self.error(match byte {
                b')' => "expected ')'",
                b'(' => "expected '('",
                _ => "expected a token",
            })
        }
    }

    fn emit(&mut self, op: Op, stack_effect: i32) -> PResult<()> {
        if self.prog.len >= MAX_OPS {
            return self.error("expression is too long");
        }
        self.prog.ops[self.prog.len] = op;
        self.prog.len += 1;
        self.depth += stack_effect;
        self.max_depth = self.max_depth.max(self.depth);
        if self.depth < 0 {
            return self.error("malformed expression");
        }
        if self.max_depth > MAX_DEPTH {
            return self.error("expression nests too deeply");
        }
        Ok(())
    }

    fn parse(&mut self) -> PResult<()> {
        self.skip_ws();
        if self.pos == self.bytes.len() {
            return Ok(());
        }
        self.parse_or()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return self.error("unexpected characters after the expression");
        }
        if self.depth != 1 {
            return self.error("malformed expression");
        }
        self.prog.integrators = self.integrates as usize;
        Ok(())
    }

    fn parse_or(&mut self) -> PResult<()> {
        self.parse_and()?;
        loop {
            if self.eat(b'|') {
                if self.eat(b'|') {}
                self.parse_and()?;
                self.emit(Op::Or, -1)?;
            } else {
                return Ok(());
            }
        }
    }

    fn parse_and(&mut self) -> PResult<()> {
        self.parse_cmp()?;
        loop {
            if self.eat(b'&') {
                if self.eat(b'&') {}
                self.parse_cmp()?;
                self.emit(Op::And, -1)?;
            } else {
                return Ok(());
            }
        }
    }

    fn parse_cmp(&mut self) -> PResult<()> {
        self.parse_add()?;
        loop {
            let op = if self.starts_with("==") {
                self.pos += 2;
                Some(Op::Eq)
            } else if self.starts_with("!=") {
                self.pos += 2;
                Some(Op::Ne)
            } else if self.starts_with("<=") {
                self.pos += 2;
                Some(Op::Le)
            } else if self.starts_with(">=") {
                self.pos += 2;
                Some(Op::Ge)
            } else if self.starts_with("<>") {
                self.pos += 2;
                Some(Op::Ne)
            } else if self.eat(b'<') {
                Some(Op::Lt)
            } else if self.eat(b'>') {
                Some(Op::Gt)
            } else {
                None
            };
            match op {
                Some(op) => {
                    self.parse_add()?;
                    self.emit(op, -1)?;
                }
                None => return Ok(()),
            }
        }
    }

    fn starts_with(&mut self, text: &str) -> bool {
        self.skip_ws();
        self.bytes[self.pos..].starts_with(text.as_bytes())
    }

    fn parse_add(&mut self) -> PResult<()> {
        self.parse_mul()?;
        loop {
            if self.eat(b'+') {
                self.parse_mul()?;
                self.emit(Op::Add, -1)?;
            } else if self.eat(b'-') {
                self.parse_mul()?;
                self.emit(Op::Sub, -1)?;
            } else {
                return Ok(());
            }
        }
    }

    fn starts_value(&mut self) -> bool {
        match self.peek() {
            Some(b) => {
                b.is_ascii_alphabetic() || b == b'_' || b == b'.' || b == b'(' || b.is_ascii_digit()
            }
            None => false,
        }
    }

    fn parse_mul(&mut self) -> PResult<()> {
        self.parse_unary()?;
        loop {
            if self.eat(b'*') {
                self.parse_unary()?;
                self.emit(Op::Mul, -1)?;
            } else if self.eat(b'/') {
                self.parse_unary()?;
                self.emit(Op::Div, -1)?;
            } else if self.eat(b'%') {
                self.parse_unary()?;
                self.emit(Op::Rem, -1)?;
            } else if self.starts_value() {
                // ExprTk-style implicit multiplication: 2t, 0.5sin(x), 2(1+A1).
                self.parse_unary()?;
                self.emit(Op::Mul, -1)?;
            } else {
                return Ok(());
            }
        }
    }

    fn parse_unary(&mut self) -> PResult<()> {
        if self.eat(b'+') {
            return self.parse_unary();
        }
        if self.eat(b'-') {
            self.parse_unary()?;
            return self.emit(Op::Neg, 0);
        }
        self.parse_pow()
    }

    fn parse_pow(&mut self) -> PResult<()> {
        self.parse_primary()?;
        if self.eat(b'^') {
            self.parse_unary()?;
            self.emit(Op::Pow, -1)?;
        }
        Ok(())
    }

    fn parse_primary(&mut self) -> PResult<()> {
        self.skip_ws();
        let Some(b) = self.bytes.get(self.pos).copied() else {
            return self.error("expected a value");
        };
        if b == b'(' {
            self.pos += 1;
            self.nest += 1;
            if self.nest > MAX_NEST {
                return self.error("expression nests too deeply");
            }
            self.parse_or()?;
            self.nest -= 1;
            return self.expect(b')');
        }
        if b.is_ascii_digit()
            || (b == b'.' && self.bytes.get(self.pos + 1).is_some_and(u8::is_ascii_digit))
        {
            return self.parse_number();
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            return self.parse_name();
        }
        self.error("expected a value")
    }

    fn parse_number(&mut self) -> PResult<()> {
        let start = self.pos;
        let mut digits = false;
        while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
            self.pos += 1;
            digits = true;
        }
        if self.bytes.get(self.pos) == Some(&b'.') {
            self.pos += 1;
            while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
                digits = true;
            }
        }
        if !digits {
            return self.error("expected a number");
        }
        if self
            .bytes
            .get(self.pos)
            .is_some_and(|b| *b == b'e' || *b == b'E')
        {
            let save = self.pos;
            self.pos += 1;
            if self
                .bytes
                .get(self.pos)
                .is_some_and(|b| *b == b'+' || *b == b'-')
            {
                self.pos += 1;
            }
            let before = self.pos;
            while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
            }
            if self.pos == before {
                self.pos = save;
            }
        }
        let Ok(value) = self.src[start..self.pos].parse::<f32>() else {
            return self.error("invalid number");
        };
        if !value.is_finite() {
            return self.error("invalid number");
        }
        self.emit(Op::Num(value), 1)
    }

    fn parse_name(&mut self) -> PResult<()> {
        let start = self.pos;
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            self.pos += 1;
        }
        let name = &self.src[start..self.pos];
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'(') {
            return self.parse_call(name);
        }
        let var = match name {
            "t" => Var::T,
            "seed" => Var::Seed,
            "pi" => return self.emit(Op::Num(std::f32::consts::PI), 1),
            "e" => return self.emit(Op::Num(std::f32::consts::E), 1),
            _ if self.scope == Scope::Output => match name {
                "f" => Var::F,
                "rel" => Var::Rel,
                "trel" => Var::TRel,
                "A1" => Var::A1,
                "A2" => Var::A2,
                "A3" => Var::A3,
                "key" => Var::Key,
                "bnote" => Var::BNote,
                "srate" => Var::SRate,
                "v" => Var::V,
                "tempo" => Var::Tempo,
                _ => return self.error("unknown variable"),
            },
            "srate" => Var::SRate,
            _ => return self.error("unknown variable"),
        };
        self.emit(Op::Var(var), 1)
    }

    fn parse_call(&mut self, name: &str) -> PResult<()> {
        self.expect(b'(')?;
        self.nest += 1;
        if self.nest > MAX_NEST {
            return self.error("expression nests too deeply");
        }
        let mut args = 0u8;
        self.skip_ws();
        if !self.eat(b')') {
            loop {
                self.parse_or()?;
                args += 1;
                if args > 3 {
                    return self.error("too many function arguments");
                }
                if self.eat(b',') {
                    continue;
                }
                self.expect(b')')?;
                break;
            }
        }
        if name == "integrate" {
            if self.scope != Scope::Output {
                return self.error("integrate() is only available in output expressions");
            }
            if args != 1 {
                return self.error("wrong number of function arguments");
            }
            if self.integrates as usize >= MAX_INTEGRATORS {
                return self.error("too many integrate() calls");
            }
            let index = self.integrates;
            self.integrates += 1;
            self.nest -= 1;
            return self.emit(Op::Integrate(index), 0);
        }
        let func = match name {
            "sinew" => Func::SineW,
            "squarew" => Func::SquareW,
            "trianglew" => Func::TriangleW,
            "saww" => Func::SawW,
            "moogsaww" => Func::MoogSawW,
            "moogw" => Func::MoogW,
            "expw" => Func::ExpW,
            "expnw" => Func::ExpNW,
            "cent" => Func::Cent,
            "semitone" => Func::Semitone,
            "rand" => Func::Rand,
            "randv" => Func::RandV,
            "randsv" => Func::RandSV,
            "last" => Func::Last,
            "abs" => Func::Abs,
            "sin" => Func::Sin,
            "cos" => Func::Cos,
            "tan" => Func::Tan,
            "asin" => Func::Asin,
            "acos" => Func::Acos,
            "atan" => Func::Atan,
            "atan2" => Func::Atan2,
            "sinh" => Func::Sinh,
            "cosh" => Func::Cosh,
            "tanh" => Func::Tanh,
            "asinh" => Func::Asinh,
            "acosh" => Func::Acosh,
            "atanh" => Func::Atanh,
            "exp" => Func::Exp,
            "log" | "ln" => Func::Ln,
            "log2" => Func::Log2,
            "log10" => Func::Log10,
            "logn" => Func::Logn,
            "pow" => Func::Pow,
            "sqrt" => Func::Sqrt,
            "min" => Func::Min,
            "max" => Func::Max,
            "floor" => Func::Floor,
            "ceil" => Func::Ceil,
            "round" => Func::Round,
            "trunc" => Func::Trunc,
            "frac" => Func::Frac,
            "sgn" => Func::Sgn,
            "mod" => Func::Mod,
            "clamp" => Func::Clamp,
            "hypot" => Func::Hypot,
            "sinc" => Func::Sinc,
            "avg" => Func::Avg,
            "cot" => Func::Cot,
            "W1" => Func::Wave1,
            "W2" => Func::Wave2,
            "W3" => Func::Wave3,
            _ => return self.error("unknown function"),
        };
        if self.scope != Scope::Output && matches!(func, Func::Wave1 | Func::Wave2 | Func::Wave3) {
            return self.error("wave tables are only available in output expressions");
        }
        if matches!(func, Func::Last | Func::RandV) && self.scope != Scope::Output {
            return self.error("last() is only available in output expressions");
        }
        if func.arity() != args {
            return self.error("wrong number of function arguments");
        }
        self.nest -= 1;
        self.emit(Op::Call(func), 1 - i32::from(args))
    }
}

pub fn compile(src: &str, output: bool) -> Result<Program, CompileError> {
    if src.len() > MAX_TEXT {
        return Err(CompileError {
            pos: MAX_TEXT,
            message: "expression is too long",
        });
    }
    let scope = if output { Scope::Output } else { Scope::Wave };
    let mut c = Compiler::new(src, scope);
    c.parse()?;
    Ok(c.prog)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EvalVars {
    pub t: f32,
    pub f: f32,
    pub rel: f32,
    pub trel: f32,
    pub a1: f32,
    pub a2: f32,
    pub a3: f32,
    pub key: f32,
    pub bnote: f32,
    pub srate: f32,
    pub v: f32,
    pub tempo: f32,
    pub seed: f32,
}

pub struct EvalState {
    integrate: [f64; MAX_INTEGRATORS],
    history: Vec<f32>,
    hist_pos: usize,
    hist_filled: usize,
    rng: u32,
    seed: u32,
}

impl EvalState {
    pub fn new(rate: f32) -> Self {
        let len = (rate.max(8_000.0) * 1.1).ceil() as usize;
        Self {
            integrate: [0.0; MAX_INTEGRATORS],
            history: vec![0.0; len],
            hist_pos: 0,
            hist_filled: 0,
            rng: 0x9e37_79b9,
            seed: 1,
        }
    }

    pub fn reset(&mut self, seed: u32) {
        self.integrate = [0.0; MAX_INTEGRATORS];
        self.hist_pos = 0;
        self.hist_filled = 0;
        self.rng = seed | 1;
        self.seed = seed;
    }

    fn push(&mut self, value: f32) {
        if self.history.is_empty() {
            return;
        }
        self.history[self.hist_pos] = if value.is_finite() { value } else { 0.0 };
        self.hist_pos = (self.hist_pos + 1) % self.history.len();
        self.hist_filled = (self.hist_filled + 1).min(self.history.len());
    }

    fn last(&self, n: f32) -> f32 {
        if !(1.0..=self.hist_filled as f32).contains(&n) || self.history.is_empty() {
            return 0.0;
        }
        let back = n as usize;
        let index = (self.hist_pos + self.history.len() - back) % self.history.len();
        self.history[index]
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 8_388_608.0 - 1.0
    }
}

fn finite(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-1.0e9, 1.0e9)
    } else {
        0.0
    }
}

fn positive_frac(x: f32) -> f32 {
    let f = x.fract();
    if f < 0.0 { f + 1.0 } else { f }
}

fn table_read(t: f32, table: &WaveTable) -> f32 {
    let x = positive_frac(t) * TABLE_LEN as f32;
    if table.interpolate {
        let i = x as usize % TABLE_LEN;
        let frac = x - x.floor();
        table.data[i] + (table.data[(i + 1) % TABLE_LEN] - table.data[i]) * frac
    } else {
        table.data[(x as usize).min(TABLE_LEN - 1)]
    }
}

fn hash64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn random_at(index: f32, seed: u32) -> f32 {
    if index < 0.0 || !index.is_finite() {
        return 0.0;
    }
    let h = hash64(u64::from(index as u32) ^ (u64::from(seed) << 32));
    (h >> 40) as f32 / 8_388_608.0 - 1.0
}

fn eval_program(prog: &Program, vars: &EvalVars, set: &CompiledSet, state: &mut EvalState) -> f32 {
    if prog.len == 0 {
        return 0.0;
    }
    let mut stack = [0.0f32; 64];
    let mut sp = 0usize;
    for op in &prog.ops[..prog.len] {
        match *op {
            Op::Nop => {}
            Op::Num(v) => {
                if sp >= stack.len() {
                    return 0.0;
                }
                stack[sp] = v;
                sp += 1;
            }
            Op::Var(v) => {
                if sp >= stack.len() {
                    return 0.0;
                }
                stack[sp] = match v {
                    Var::T => vars.t,
                    Var::F => vars.f,
                    Var::Rel => vars.rel,
                    Var::TRel => vars.trel,
                    Var::A1 => vars.a1,
                    Var::A2 => vars.a2,
                    Var::A3 => vars.a3,
                    Var::Key => vars.key,
                    Var::BNote => vars.bnote,
                    Var::SRate => vars.srate,
                    Var::V => vars.v,
                    Var::Tempo => vars.tempo,
                    Var::Seed => vars.seed,
                };
                sp += 1;
            }
            Op::Neg => {
                if sp == 0 {
                    return 0.0;
                }
                stack[sp - 1] = finite(-stack[sp - 1]);
            }
            Op::Add
            | Op::Sub
            | Op::Mul
            | Op::Div
            | Op::Rem
            | Op::Pow
            | Op::Lt
            | Op::Le
            | Op::Gt
            | Op::Ge
            | Op::Eq
            | Op::Ne
            | Op::And
            | Op::Or => {
                if sp < 2 {
                    return 0.0;
                }
                let b = stack[sp - 1];
                let a = stack[sp - 2];
                sp -= 1;
                stack[sp - 1] = match *op {
                    Op::Add => finite(a + b),
                    Op::Sub => finite(a - b),
                    Op::Mul => finite(a * b),
                    Op::Div => finite(a / b),
                    Op::Rem => finite(a % b),
                    Op::Pow => {
                        let r = finite(a.powf(b));
                        println!("pow a={a} b={b} sp={sp} r={r}");
                        r
                    }
                    Op::Lt => f32::from(a < b),
                    Op::Le => f32::from(a <= b),
                    Op::Gt => f32::from(a > b),
                    Op::Ge => f32::from(a >= b),
                    Op::Eq => f32::from((a - b).abs() < 1e-7),
                    Op::Ne => f32::from((a - b).abs() >= 1e-7),
                    Op::And => f32::from(a != 0.0 && b != 0.0),
                    Op::Or => f32::from(a != 0.0 || b != 0.0),
                    _ => 0.0,
                };
            }
            Op::Call(func) => {
                let arity = usize::from(func.arity());
                if sp < arity {
                    return 0.0;
                }
                let base = sp - arity;
                let x = stack[base];
                let y = if arity > 1 { stack[base + 1] } else { 0.0 };
                let z = if arity > 2 { stack[base + 2] } else { 0.0 };
                let out = match func {
                    Func::SineW => (positive_frac(x) * std::f32::consts::TAU).sin(),
                    Func::SquareW => {
                        if positive_frac(x) >= 0.5 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                    Func::TriangleW => {
                        let t = positive_frac(x);
                        if t < 0.25 {
                            t * 4.0
                        } else if t < 0.75 {
                            2.0 - t * 4.0
                        } else {
                            t * 4.0 - 4.0
                        }
                    }
                    Func::SawW => 2.0 * positive_frac(x) - 1.0,
                    Func::MoogSawW => {
                        let t = positive_frac(x);
                        if t < 0.5 {
                            -1.0 + t * 4.0
                        } else {
                            1.0 - 2.0 * t
                        }
                    }
                    Func::MoogW => {
                        let mut t = positive_frac(x);
                        if t > 0.5 {
                            t = 1.0 - t;
                            -1.0 + 4.0 * t * t
                        } else {
                            -1.0 + 8.0 * t * t
                        }
                    }
                    Func::ExpW => {
                        let mut t = positive_frac(x);
                        if t > 0.5 {
                            t = 1.0 - t;
                        }
                        -1.0 + 8.0 * t * t
                    }
                    Func::ExpNW => {
                        let t = positive_frac(x);
                        if t > 0.5 {
                            -1.0 + 8.0 * (1.0 - t) * t
                        } else {
                            -1.0 + 8.0 * t * t
                        }
                    }
                    Func::Cent => (x / 1200.0).exp2(),
                    Func::Semitone => (x / 12.0).exp2(),
                    Func::Rand => state.random(),
                    Func::RandV => random_at(x, state.seed),
                    Func::RandSV => random_at(x, y as u32),
                    Func::Last => state.last(x),
                    Func::Abs => x.abs(),
                    Func::Sin => x.sin(),
                    Func::Cos => x.cos(),
                    Func::Tan => x.tan(),
                    Func::Asin => x.asin(),
                    Func::Acos => x.acos(),
                    Func::Atan => x.atan(),
                    Func::Atan2 => x.atan2(y),
                    Func::Sinh => x.sinh(),
                    Func::Cosh => x.cosh(),
                    Func::Tanh => x.tanh(),
                    Func::Asinh => x.asinh(),
                    Func::Acosh => x.acosh(),
                    Func::Atanh => x.atanh(),
                    Func::Exp => x.exp(),
                    Func::Ln => x.ln(),
                    Func::Log2 => x.log2(),
                    Func::Log10 => x.log10(),
                    Func::Logn => x.log(y),
                    Func::Pow => x.powf(y),
                    Func::Sqrt => x.sqrt(),
                    Func::Min => x.min(y),
                    Func::Max => x.max(y),
                    Func::Floor => x.floor(),
                    Func::Ceil => x.ceil(),
                    Func::Round => x.round(),
                    Func::Trunc => x.trunc(),
                    Func::Frac => x - x.floor(),
                    Func::Sgn => {
                        if x > 0.0 {
                            1.0
                        } else if x < 0.0 {
                            -1.0
                        } else {
                            0.0
                        }
                    }
                    Func::Mod => x % y,
                    Func::Clamp => x.max(y).min(z),
                    Func::Hypot => x.hypot(y),
                    Func::Sinc => {
                        if x.abs() < 1e-7 {
                            1.0
                        } else {
                            (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x)
                        }
                    }
                    Func::Avg => (x + y) * 0.5,
                    Func::Cot => 1.0 / x.tan(),
                    Func::Wave1 => table_read(x, &set.tables[0]),
                    Func::Wave2 => table_read(x, &set.tables[1]),
                    Func::Wave3 => table_read(x, &set.tables[2]),
                };
                sp = base;
                stack[sp] = finite(out);
                sp += 1;
            }
            Op::Integrate(index) => {
                if sp == 0 {
                    return 0.0;
                }
                let index = usize::from(index);
                let rate = vars.srate.max(1.0);
                let out = if index < MAX_INTEGRATORS {
                    let old = state.integrate[index];
                    state.integrate[index] =
                        (state.integrate[index] + f64::from(stack[sp - 1])).clamp(-1.0e12, 1.0e12);
                    (old / f64::from(rate)) as f32
                } else {
                    0.0
                };
                stack[sp - 1] = finite(out);
            }
        }
    }
    if sp == 0 { 0.0 } else { finite(stack[sp - 1]) }
}

fn build_table(prog: &Program, interpolate: bool, smooth: f32, seed: u32) -> WaveTable {
    let mut table = WaveTable {
        data: [0.0; TABLE_LEN],
        interpolate,
    };
    if prog.is_valid() {
        let mut state = EvalState::new(TABLE_LEN as f32);
        state.reset(seed);
        let empty = CompiledSet {
            outputs: std::array::from_fn(|_| Program::empty()),
            tables: std::array::from_fn(|_| WaveTable::default()),
        };
        for i in 0..TABLE_LEN {
            let vars = EvalVars {
                t: i as f32 / TABLE_LEN as f32,
                srate: TABLE_LEN as f32,
                seed: seed as f32,
                ..EvalVars::default()
            };
            table.data[i] = eval_program(prog, &vars, &empty, &mut state).clamp(-1.0, 1.0);
        }
    } else {
        for (i, v) in table.data.iter_mut().enumerate() {
            *v = (std::f32::consts::TAU * i as f32 / TABLE_LEN as f32).sin();
        }
    }
    if smooth > 0.01 {
        let radius = ((smooth * 5.0) as usize) | 1;
        let radius = radius.min(511);
        let sigma = smooth.max(0.01);
        let mut weights = [0.0f32; 512];
        let center = radius / 2;
        let mut sum = 0.0;
        for (i, w) in weights[..radius].iter_mut().enumerate() {
            let d = (i as f32 - center as f32) / sigma;
            *w = (-0.5 * d * d).exp();
            sum += *w;
        }
        if sum > 0.0 {
            let mut out = [0.0f32; TABLE_LEN];
            for (i, o) in out.iter_mut().enumerate() {
                let mut acc = 0.0;
                for j in 0..radius {
                    let idx = (i + TABLE_LEN + j - center) % TABLE_LEN;
                    acc += table.data[idx] * weights[j];
                }
                *o = (acc / sum).clamp(-1.0, 1.0);
            }
            table.data = out;
        }
    }
    table
}

fn text_hash(texts: &Texts, smooth: [f32; 3], interp: [bool; 3]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for i in 0..5 {
        for b in texts.get(i).bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for v in smooth {
        h ^= u64::from(v.to_bits());
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for v in interp {
        h ^= u64::from(v);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn build(
    texts: &Texts,
    smooth: [f32; 3],
    interp: [bool; 3],
) -> (CompiledSet, [Option<CompileError>; 5]) {
    let mut errors = [None; 5];
    let mut table_programs = [Program::empty(), Program::empty(), Program::empty()];
    for i in 0..3 {
        match compile(texts.get(i), false) {
            Ok(p) => table_programs[i] = p,
            Err(e) => errors[i] = Some(e),
        }
    }
    let mut outputs = [Program::empty(), Program::empty()];
    for i in 0..2 {
        match compile(texts.get(3 + i), true) {
            Ok(p) => outputs[i] = p,
            Err(e) => errors[3 + i] = Some(e),
        }
    }
    let seed = text_hash(texts, smooth, interp) as u32;
    let tables = std::array::from_fn(|i| {
        build_table(
            &table_programs[i],
            interp[i],
            smooth[i],
            seed.wrapping_add(i as u32 * 0x9e37),
        )
    });
    (CompiledSet { outputs, tables }, errors)
}

/// The editor's graph: a wave table, or the first second of an output expression at A4.
pub fn preview(set: &CompiledSet, index: usize, points: usize) -> Vec<f32> {
    if index < 3 {
        return (0..points)
            .map(|i| set.tables[index].data[(i * TABLE_LEN / points.max(1)) % TABLE_LEN])
            .collect();
    }
    let out = index - 3;
    let mut state = EvalState::new(TABLE_LEN as f32);
    state.reset(0x1234_5678);
    (0..points)
        .map(|i| {
            let t = i as f32 / points.max(1) as f32;
            let vars = EvalVars {
                t,
                f: 220.0,
                a1: 1.0,
                a2: 1.0,
                a3: 1.0,
                key: 69.0,
                bnote: 69.0,
                srate: 48_000.0,
                v: 1.0,
                tempo: 120.0,
                seed: 0.5,
                ..EvalVars::default()
            };
            let v = eval_program(&set.outputs[out], &vars, set, &mut state);
            state.push(v);
            v
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub a1: f32,
    pub a2: f32,
    pub a3: f32,
    pub pan1: f32,
    pub pan2: f32,
    pub release_ms: f32,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            a1: 1.0,
            a2: 1.0,
            a3: 1.0,
            pan1: 1.0,
            pan2: -1.0,
            release_ms: 50.0,
        }
    }
}

struct Voice {
    active: bool,
    released: bool,
    note: u8,
    hz: f32,
    velocity: f32,
    age: u64,
    release_age: u64,
    rel: f32,
    started: u64,
    silent: u64,
    tail: f32,
    o1: EvalState,
    o2: EvalState,
}

impl Voice {
    fn new(rate: f32) -> Self {
        Self {
            active: false,
            released: false,
            note: 0,
            hz: 0.0,
            velocity: 1.0,
            age: 0,
            release_age: 0,
            rel: 0.0,
            started: 0,
            silent: 0,
            tail: 1.0,
            o1: EvalState::new(rate),
            o2: EvalState::new(rate),
        }
    }

    fn reset_expr(&mut self, seed: u32) {
        self.o1.reset(seed);
        self.o2.reset(seed.wrapping_mul(0x9e37_79b9).rotate_left(7));
    }
}

pub struct Engine {
    rate: f32,
    pub compiled: CompiledSet,
    hash: u64,
    voices: [Voice; MAX_VOICES],
    serial: u64,
    rng: u32,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        let rate = rate.max(8_000.0);
        let texts = Texts::default();
        let (compiled, _) = build(&texts, [0.0; 3], [false; 3]);
        Self {
            rate,
            hash: text_hash(&texts, [0.0; 3], [false; 3]),
            compiled,
            voices: std::array::from_fn(|_| Voice::new(rate)),
            serial: 1,
            rng: 0x1357_9bdf,
        }
    }

    /// Recompiles when any expression or wave option changed. Compilation is bounded and allocation-free;
    /// it only happens on the main thread (`initialize`), never in the audio callback.
    pub fn refresh(&mut self, texts: &Texts, smooth: [f32; 3], interp: [bool; 3]) {
        let h = text_hash(texts, smooth, interp);
        if h == self.hash {
            return;
        }
        let (compiled, _) = build(texts, smooth, interp);
        self.hash = h;
        self.install(compiled);
    }

    /// Takes a set compiled on the editor/main thread. The audio callback only copies pointers and resets
    /// per-voice expression state; it never parses or fills a table.
    pub fn install(&mut self, compiled: CompiledSet) {
        self.compiled = compiled;
        for i in 0..self.voices.len() {
            if self.voices[i].active {
                let seed = self.next_seed();
                self.voices[i].reset_expr(seed);
            }
        }
    }

    fn next_seed(&mut self) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.active = false;
            v.released = false;
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let slot = self
            .voices
            .iter()
            .position(|v| !v.active)
            .or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.started)
                    .map(|(i, _)| i)
            })
            .unwrap_or(0);
        let serial = self.serial;
        self.serial = self.serial.wrapping_add(1);
        let seed = self.next_seed() ^ (u32::from(note) << 8) ^ serial as u32;
        let voice = &mut self.voices[slot];
        voice.active = true;
        voice.released = false;
        voice.note = note;
        voice.hz = 440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0);
        voice.velocity = velocity.clamp(0.02, 1.0);
        voice.age = 0;
        voice.release_age = 0;
        voice.rel = 0.0;
        voice.started = serial;
        voice.silent = 0;
        voice.tail = 1.0;
        voice.reset_expr(seed);
    }

    pub fn note_off(&mut self, note: u8) {
        for v in &mut self.voices {
            if v.active && !v.released && v.note == note {
                v.released = true;
                v.release_age = v.age;
                v.rel = 0.0;
            }
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], tempo: f32, controls: &Controls) {
        let n = l.len().min(r.len());
        let rate = self.rate;
        let rel_inc = if controls.release_ms <= 0.0 {
            1.0
        } else {
            (1000.0 / (f64::from(rate) * f64::from(controls.release_ms.max(0.1)))) as f32
        };
        let pn1 = controls.pan1.clamp(-1.0, 1.0) * 0.5;
        let pn2 = controls.pan2.clamp(-1.0, 1.0) * 0.5;
        let o1_active = self.compiled.outputs[0].is_valid();
        let o2_active = self.compiled.outputs[1].is_valid();
        let silent_limit = (SILENCE * rate) as u64;
        let tail_limit = (RELEASE_TAIL * rate) as u64;
        let tail_fade = (0.05 * rate).max(1.0);

        for sample in 0..n {
            let mut left = 0.0;
            let mut right = 0.0;
            for voice in &mut self.voices {
                if !voice.active {
                    continue;
                }
                let t = voice.age as f32 / rate;
                let trel = if voice.released {
                    (voice.age.saturating_sub(voice.release_age)) as f32 / rate
                } else {
                    0.0
                };
                let vars = EvalVars {
                    t,
                    f: voice.hz,
                    rel: voice.rel,
                    trel,
                    a1: controls.a1,
                    a2: controls.a2,
                    a3: controls.a3,
                    key: f32::from(voice.note),
                    bnote: 69.0,
                    srate: rate,
                    v: voice.velocity,
                    tempo,
                    seed: voice.o1.seed as f32,
                };
                let o1 = if o1_active {
                    eval_program(
                        &self.compiled.outputs[0],
                        &vars,
                        &self.compiled,
                        &mut voice.o1,
                    )
                } else {
                    0.0
                };
                voice.o1.push(o1);
                let mut vars2 = vars;
                vars2.seed = voice.o2.seed as f32;
                let o2 = if o2_active {
                    eval_program(
                        &self.compiled.outputs[1],
                        &vars2,
                        &self.compiled,
                        &mut voice.o2,
                    )
                } else {
                    0.0
                };
                voice.o2.push(o2);
                let gain = voice.velocity * voice.tail;
                let ll = ((-pn1 + 0.5) * o1 + (-pn2 + 0.5) * o2) * gain;
                let rr = ((pn1 + 0.5) * o1 + (pn2 + 0.5) * o2) * gain;
                left += ll;
                right += rr;
                voice.age = voice.age.saturating_add(1);
                if voice.released {
                    voice.rel = (voice.rel + rel_inc).min(1.0);
                    let peak = ll.abs().max(rr.abs());
                    if peak < 1.0e-4 {
                        voice.silent = voice.silent.saturating_add(1);
                    } else {
                        voice.silent = 0;
                    }
                    if voice.age.saturating_sub(voice.release_age)
                        > tail_limit.saturating_sub(tail_fade as u64)
                    {
                        voice.tail = (voice.tail - 1.0 / tail_fade).max(0.0);
                    }
                    if voice.tail <= 0.0 || voice.silent >= silent_limit {
                        voice.active = false;
                    }
                }
            }
            l[sample] = (left * GAIN).clamp(-MAX_OUTPUT, MAX_OUTPUT);
            r[sample] = (right * GAIN).clamp(-MAX_OUTPUT, MAX_OUTPUT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls() -> Controls {
        Controls {
            a1: 1.0,
            a2: 1.0,
            a3: 1.0,
            pan1: 0.0,
            pan2: 0.0,
            release_ms: 50.0,
        }
    }

    fn set(texts: &Texts) -> CompiledSet {
        build(texts, [0.0; 3], [false; 3]).0
    }

    fn evaluate(src: &str, t: f32) -> f32 {
        let texts = Texts {
            w1: "sinew(t)".into(),
            w2: "trianglew(t)".into(),
            w3: "saww(t)".into(),
            o1: src.into(),
            o2: String::new(),
        };
        let set = set(&texts);
        let mut state = EvalState::new(48_000.0);
        state.reset(7);
        let vars = EvalVars {
            t,
            f: 220.0,
            a1: 1.0,
            a2: 1.0,
            a3: 1.0,
            key: 60.0,
            bnote: 69.0,
            srate: 48_000.0,
            v: 1.0,
            tempo: 120.0,
            seed: 1.0,
            ..EvalVars::default()
        };
        eval_program(&set.outputs[0], &vars, &set, &mut state)
    }

    #[test]
    fn implicit_multiplication_and_precedence() {
        assert!((evaluate("2t", 0.25) - 0.5).abs() < 1e-5);
        println!(
            "pow={} two_t={} neg={}",
            evaluate("2^3^2", 0.0),
            evaluate("2t", 0.25),
            evaluate("-(2t)^2", 0.5)
        );
        let e = compile("2^3^2", true);
        println!(
            "compile={:?}",
            e.as_ref().map(|p| (p.len, p.integrators)).map_err(|e| e)
        );
        if let Ok(p) = &e {
            println!("ops={:?}", &p.ops[..p.len]);
        }
        assert!((evaluate("2^3^2", 0.0) - 512.0).abs() < 1e-3);
        assert!((evaluate("-(2t)^2", 0.5) + 1.0).abs() < 1e-5);
    }

    #[test]
    fn wave_expressions_build_tables() {
        let texts = Texts {
            w1: "saww(t)".into(),
            w2: "squarew(t)".into(),
            w3: "sinew(t)".into(),
            o1: "W1(t)".into(),
            o2: "W2(t)".into(),
        };
        let set = set(&texts);
        assert!(set.tables[0].data[1024] < -0.4 && set.tables[0].data[3072] > 0.4);
        assert!(set.tables[1].data[100] > 0.9 && set.tables[1].data[3000] < -0.9);
        assert!((set.tables[2].data[1024] - 1.0).abs() < 0.01);
    }

    #[test]
    fn invalid_expression_is_silent() {
        let texts = Texts {
            o1: "sinew((".into(),
            o2: String::new(),
            ..Texts::default()
        };
        let (set, errors) = build(&texts, [0.0; 3], [false; 3]);
        assert!(errors[3].is_some());
        assert!(!set.outputs[0].is_valid());
        let mut e = Engine::new(48_000.0);
        e.compiled = set;
        e.note_on(60, 1.0);
        let mut l = vec![0.0; 4096];
        let mut r = vec![0.0; 4096];
        e.process(&mut l, &mut r, 120.0, &controls());
        assert!(l.iter().all(|v| *v == 0.0));
    }

    #[test]
    fn integrate_drives_the_oscillator_at_the_note_frequency() {
        let mut e = Engine::new(48_000.0);
        let texts = Texts {
            o1: "sinew(integrate(f))".into(),
            o2: String::new(),
            ..Texts::default()
        };
        let (compiled, _) = build(&texts, [0.0; 3], [false; 3]);
        e.compiled = compiled;
        e.note_on(69, 1.0);
        let mut l = vec![0.0; 48_000];
        let mut r = vec![0.0; 48_000];
        e.process(&mut l, &mut r, 120.0, &controls());
        let crossings = l.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!(
            (crossings as i32 - 440).abs() <= 3,
            "expected 440 cycles, got {crossings}"
        );
    }

    #[test]
    fn note_off_releases_and_ends_the_voice() {
        let mut e = Engine::new(48_000.0);
        let texts = Texts {
            o1: "sinew(integrate(f))*2^(-40trel)".into(),
            o2: String::new(),
            ..Texts::default()
        };
        let (compiled, _) = build(&texts, [0.0; 3], [false; 3]);
        e.compiled = compiled;
        e.note_on(60, 1.0);
        let mut l = vec![0.0; 2048];
        let mut r = vec![0.0; 2048];
        e.process(&mut l, &mut r, 120.0, &controls());
        e.note_off(60);
        let mut l = vec![0.0; 96_000];
        let mut r = vec![0.0; 96_000];
        e.process(&mut l, &mut r, 120.0, &controls());
        assert!(e.voices.iter().all(|v| !v.active));
    }

    #[test]
    fn polyphony_mixes_two_notes() {
        let mut e = Engine::new(48_000.0);
        let texts = Texts {
            o1: "sinew(integrate(f))".into(),
            o2: String::new(),
            ..Texts::default()
        };
        let (compiled, _) = build(&texts, [0.0; 3], [false; 3]);
        e.compiled = compiled;
        e.note_on(60, 1.0);
        e.note_on(64, 1.0);
        let mut l = vec![0.0; 4800];
        let mut r = vec![0.0; 4800];
        e.process(&mut l, &mut r, 120.0, &controls());
        let rms = (l.iter().map(|v| v * v).sum::<f32>() / l.len() as f32).sqrt();
        assert!(rms > 1e-3);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
    }

    #[test]
    fn parser_is_bounded() {
        let too_long = "1+".repeat(MAX_TEXT);
        assert!(compile(&too_long, true).is_err());
        let deep = format!("{}1{}", "(".repeat(64), ")".repeat(64));
        assert!(compile(&deep, true).is_err());
        let nested = "sinew(".repeat(40) + "t" + &")".repeat(40);
        assert!(compile(&nested, true).is_err());
    }
}
