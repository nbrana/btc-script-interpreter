use ripemd::Ripemd160;
use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::error::ScriptError;
use crate::opcode::{Instruction, Opcode};
use crate::script_num::{cast_to_bool, decode_script_num, encode_script_num};

#[derive(Debug, Default)]
pub struct Interpreter {
    stack: Vec<Vec<u8>>,
    alt_stack: Vec<Vec<u8>>,
    exec_stack: Vec<bool>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stack(&self) -> &[Vec<u8>] {
        &self.stack
    }

    pub fn push_stack_item(&mut self, item: Vec<u8>) {
        self.stack.push(item);
    }

    pub fn execute(&mut self, instructions: &[Instruction]) -> Result<(), ScriptError> {
        for (pc, instruction) in instructions.iter().enumerate() {
            match instruction {
                Instruction::Push(bytes) => {
                    if self.should_execute() {
                        self.stack.push(bytes.clone());
                    }
                }
                Instruction::Op(op) => self.execute_opcode(*op, pc)?,
            }
        }

        if !self.exec_stack.is_empty() {
            return Err(ScriptError::Runtime(
                "unmatched conditional opcode: missing OP_ENDIF".to_string(),
            ));
        }

        Ok(())
    }

    fn should_execute(&self) -> bool {
        self.exec_stack.iter().all(|v| *v)
    }

    fn execute_opcode(&mut self, op: Opcode, pc: usize) -> Result<(), ScriptError> {
        match op {
            Opcode::OpIf => return self.op_if(false, pc),
            Opcode::OpNotIf => return self.op_if(true, pc),
            Opcode::OpElse => return self.op_else(pc),
            Opcode::OpEndIf => return self.op_endif(pc),
            _ => {}
        }

        if !self.should_execute() {
            return Ok(());
        }

        match op {
            Opcode::OpVerify => {
                if !cast_to_bool(&self.pop_bytes("OP_VERIFY")?) {
                    return Err(self.runtime_err(pc, "OP_VERIFY failed"));
                }
            }
            Opcode::OpReturn => {
                return Err(self.runtime_err(pc, "OP_RETURN encountered"));
            }
            Opcode::OpToAltStack => {
                let v = self.pop_bytes("OP_TOALTSTACK")?;
                self.alt_stack.push(v);
            }
            Opcode::OpFromAltStack => {
                let v = self
                    .alt_stack
                    .pop()
                    .ok_or_else(|| self.runtime_err(pc, "OP_FROMALTSTACK requires alt item"))?;
                self.stack.push(v);
            }
            Opcode::OpIfDup => {
                let top = self
                    .stack
                    .last()
                    .cloned()
                    .ok_or_else(|| self.runtime_err(pc, "OP_IFDUP requires one stack item"))?;
                if cast_to_bool(&top) {
                    self.stack.push(top);
                }
            }
            Opcode::OpDepth => self.push_num(self.stack.len() as i64),
            Opcode::OpDrop => {
                self.pop_bytes("OP_DROP")?;
            }
            Opcode::OpDup => {
                let v = self.peek_bytes(0, "OP_DUP")?.to_vec();
                self.stack.push(v);
            }
            Opcode::OpNip => {
                self.require_stack(2, pc, "OP_NIP")?;
                let top = self.pop_bytes("OP_NIP")?;
                let _ = self.pop_bytes("OP_NIP")?;
                self.stack.push(top);
            }
            Opcode::OpOver => {
                self.require_stack(2, pc, "OP_OVER")?;
                let v = self.peek_bytes(1, "OP_OVER")?.to_vec();
                self.stack.push(v);
            }
            Opcode::OpPick => {
                let n = self.pop_num("OP_PICK")?;
                if n < 0 {
                    return Err(self.runtime_err(pc, "OP_PICK index cannot be negative"));
                }
                let idx = usize::try_from(n).map_err(|_| self.runtime_err(pc, "OP_PICK overflow"))?;
                let v = self.peek_bytes(idx, "OP_PICK")?.to_vec();
                self.stack.push(v);
            }
            Opcode::OpRoll => {
                let n = self.pop_num("OP_ROLL")?;
                if n < 0 {
                    return Err(self.runtime_err(pc, "OP_ROLL index cannot be negative"));
                }
                let idx = usize::try_from(n).map_err(|_| self.runtime_err(pc, "OP_ROLL overflow"))?;
                if idx >= self.stack.len() {
                    return Err(self.runtime_err(pc, "OP_ROLL index out of range"));
                }
                let remove_at = self.stack.len() - 1 - idx;
                let v = self.stack.remove(remove_at);
                self.stack.push(v);
            }
            Opcode::OpRot => {
                self.require_stack(3, pc, "OP_ROT")?;
                let c = self.pop_bytes("OP_ROT")?;
                let b = self.pop_bytes("OP_ROT")?;
                let a = self.pop_bytes("OP_ROT")?;
                self.stack.push(b);
                self.stack.push(c);
                self.stack.push(a);
            }
            Opcode::OpSwap => {
                self.require_stack(2, pc, "OP_SWAP")?;
                let b = self.pop_bytes("OP_SWAP")?;
                let a = self.pop_bytes("OP_SWAP")?;
                self.stack.push(b);
                self.stack.push(a);
            }
            Opcode::OpTuck => {
                self.require_stack(2, pc, "OP_TUCK")?;
                let top = self.pop_bytes("OP_TUCK")?;
                let second = self.pop_bytes("OP_TUCK")?;
                self.stack.push(top.clone());
                self.stack.push(second);
                self.stack.push(top);
            }
            Opcode::Op2Drop => {
                self.require_stack(2, pc, "OP_2DROP")?;
                let _ = self.pop_bytes("OP_2DROP")?;
                let _ = self.pop_bytes("OP_2DROP")?;
            }
            Opcode::Op2Dup => {
                self.require_stack(2, pc, "OP_2DUP")?;
                let a = self.peek_bytes(1, "OP_2DUP")?.to_vec();
                let b = self.peek_bytes(0, "OP_2DUP")?.to_vec();
                self.stack.push(a);
                self.stack.push(b);
            }
            Opcode::Op3Dup => {
                self.require_stack(3, pc, "OP_3DUP")?;
                let a = self.peek_bytes(2, "OP_3DUP")?.to_vec();
                let b = self.peek_bytes(1, "OP_3DUP")?.to_vec();
                let c = self.peek_bytes(0, "OP_3DUP")?.to_vec();
                self.stack.push(a);
                self.stack.push(b);
                self.stack.push(c);
            }
            Opcode::Op2Over => {
                self.require_stack(4, pc, "OP_2OVER")?;
                let a = self.peek_bytes(3, "OP_2OVER")?.to_vec();
                let b = self.peek_bytes(2, "OP_2OVER")?.to_vec();
                self.stack.push(a);
                self.stack.push(b);
            }
            Opcode::Op2Rot => {
                self.require_stack(6, pc, "OP_2ROT")?;
                let len = self.stack.len();
                let pair = self.stack.drain(len - 6..len - 4).collect::<Vec<Vec<u8>>>();
                self.stack.extend(pair);
            }
            Opcode::Op2Swap => {
                self.require_stack(4, pc, "OP_2SWAP")?;
                let d = self.pop_bytes("OP_2SWAP")?;
                let c = self.pop_bytes("OP_2SWAP")?;
                let b = self.pop_bytes("OP_2SWAP")?;
                let a = self.pop_bytes("OP_2SWAP")?;
                self.stack.push(c);
                self.stack.push(d);
                self.stack.push(a);
                self.stack.push(b);
            }
            Opcode::OpSize => {
                let len = self.peek_bytes(0, "OP_SIZE")?.len();
                self.push_num(len as i64);
            }
            Opcode::OpEqual => {
                self.binary_bytes_predicate(pc, "OP_EQUAL", |a, b| a == b)?;
            }
            Opcode::OpEqualVerify => {
                self.binary_bytes_predicate(pc, "OP_EQUALVERIFY", |a, b| a == b)?;
                if !cast_to_bool(&self.pop_bytes("OP_EQUALVERIFY")?) {
                    return Err(self.runtime_err(pc, "OP_EQUALVERIFY failed"));
                }
            }
            Opcode::Op1Add => {
                let a = self.pop_num("OP_1ADD")?;
                self.push_num(a.saturating_add(1));
            }
            Opcode::Op1Sub => {
                let a = self.pop_num("OP_1SUB")?;
                self.push_num(a.saturating_sub(1));
            }
            Opcode::OpNegate => {
                let a = self.pop_num("OP_NEGATE")?;
                self.push_num(a.saturating_neg());
            }
            Opcode::OpAbs => {
                let a = self.pop_num("OP_ABS")?;
                self.push_num(a.saturating_abs());
            }
            Opcode::OpNot => {
                let a = self.pop_num("OP_NOT")?;
                self.push_bool(a == 0);
            }
            Opcode::Op0NotEqual => {
                let a = self.pop_num("OP_0NOTEQUAL")?;
                self.push_bool(a != 0);
            }
            Opcode::OpAdd => {
                self.binary_num_op("OP_ADD", |a, b| a.saturating_add(b))?;
            }
            Opcode::OpSub => {
                self.binary_num_op("OP_SUB", |a, b| a.saturating_sub(b))?;
            }
            Opcode::OpBoolAnd => {
                self.binary_num_predicate("OP_BOOLAND", |a, b| a != 0 && b != 0)?;
            }
            Opcode::OpBoolOr => {
                self.binary_num_predicate("OP_BOOLOR", |a, b| a != 0 || b != 0)?;
            }
            Opcode::OpNumEqual => {
                self.binary_num_predicate("OP_NUMEQUAL", |a, b| a == b)?;
            }
            Opcode::OpNumEqualVerify => {
                self.binary_num_predicate("OP_NUMEQUALVERIFY", |a, b| a == b)?;
                if !cast_to_bool(&self.pop_bytes("OP_NUMEQUALVERIFY")?) {
                    return Err(self.runtime_err(pc, "OP_NUMEQUALVERIFY failed"));
                }
            }
            Opcode::OpNumNotEqual => {
                self.binary_num_predicate("OP_NUMNOTEQUAL", |a, b| a != b)?;
            }
            Opcode::OpLessThan => {
                self.binary_num_predicate("OP_LESSTHAN", |a, b| a < b)?;
            }
            Opcode::OpGreaterThan => {
                self.binary_num_predicate("OP_GREATERTHAN", |a, b| a > b)?;
            }
            Opcode::OpLessThanOrEqual => {
                self.binary_num_predicate("OP_LESSTHANOREQUAL", |a, b| a <= b)?;
            }
            Opcode::OpGreaterThanOrEqual => {
                self.binary_num_predicate("OP_GREATERTHANOREQUAL", |a, b| a >= b)?;
            }
            Opcode::OpMin => {
                self.binary_num_op("OP_MIN", |a, b| a.min(b))?;
            }
            Opcode::OpMax => {
                self.binary_num_op("OP_MAX", |a, b| a.max(b))?;
            }
            Opcode::OpWithin => {
                let max = self.pop_num("OP_WITHIN")?;
                let min = self.pop_num("OP_WITHIN")?;
                let x = self.pop_num("OP_WITHIN")?;
                self.push_bool(x >= min && x < max);
            }
            Opcode::OpRipemd160 => {
                let data = self.pop_bytes("OP_RIPEMD160")?;
                let digest = Ripemd160::digest(&data);
                self.stack.push(digest.to_vec());
            }
            Opcode::OpSha1 => {
                let data = self.pop_bytes("OP_SHA1")?;
                let digest = Sha1::digest(&data);
                self.stack.push(digest.to_vec());
            }
            Opcode::OpSha256 => {
                let data = self.pop_bytes("OP_SHA256")?;
                let digest = Sha256::digest(&data);
                self.stack.push(digest.to_vec());
            }
            Opcode::OpHash160 => {
                let data = self.pop_bytes("OP_HASH160")?;
                let sha = Sha256::digest(&data);
                let ripe = Ripemd160::digest(sha);
                self.stack.push(ripe.to_vec());
            }
            Opcode::OpHash256 => {
                let data = self.pop_bytes("OP_HASH256")?;
                let first = Sha256::digest(&data);
                let second = Sha256::digest(first);
                self.stack.push(second.to_vec());
            }
            Opcode::OpCheckSig
            | Opcode::OpCheckSigVerify
            | Opcode::OpCheckMultiSig
            | Opcode::OpCheckMultiSigVerify
            | Opcode::OpCheckLockTimeVerify
            | Opcode::OpCheckSequenceVerify => {
                return Err(self.runtime_err(
                    pc,
                    "signature/transaction-context opcode is not supported in this standalone interpreter",
                ));
            }
            Opcode::OpIf | Opcode::OpNotIf | Opcode::OpElse | Opcode::OpEndIf => unreachable!(),
        }

        Ok(())
    }

    fn op_if(&mut self, invert: bool, pc: usize) -> Result<(), ScriptError> {
        let parent_active = self.exec_stack.iter().all(|b| *b);
        if parent_active {
            let value = self.pop_bytes(if invert { "OP_NOTIF" } else { "OP_IF" })?;
            let mut cond = cast_to_bool(&value);
            if invert {
                cond = !cond;
            }
            self.exec_stack.push(cond);
        } else {
            self.exec_stack.push(false);
        }
        if self.exec_stack.len() > 100 {
            return Err(self.runtime_err(pc, "conditional nesting too deep"));
        }
        Ok(())
    }

    fn op_else(&mut self, pc: usize) -> Result<(), ScriptError> {
        if self.exec_stack.is_empty() {
            return Err(self.runtime_err(pc, "OP_ELSE without matching OP_IF"));
        }
        let idx = self.exec_stack.len() - 1;
        self.exec_stack[idx] = !self.exec_stack[idx];
        Ok(())
    }

    fn op_endif(&mut self, pc: usize) -> Result<(), ScriptError> {
        if self.exec_stack.pop().is_none() {
            return Err(self.runtime_err(pc, "OP_ENDIF without matching OP_IF"));
        }
        Ok(())
    }

    fn binary_num_op<F>(&mut self, op_name: &str, f: F) -> Result<(), ScriptError>
    where
        F: FnOnce(i64, i64) -> i64,
    {
        let b = self.pop_num(op_name)?;
        let a = self.pop_num(op_name)?;
        self.push_num(f(a, b));
        Ok(())
    }

    fn binary_num_predicate<F>(&mut self, op_name: &str, f: F) -> Result<(), ScriptError>
    where
        F: FnOnce(i64, i64) -> bool,
    {
        let b = self.pop_num(op_name)?;
        let a = self.pop_num(op_name)?;
        self.push_bool(f(a, b));
        Ok(())
    }

    fn binary_bytes_predicate<F>(&mut self, _pc: usize, op_name: &str, f: F) -> Result<(), ScriptError>
    where
        F: FnOnce(&[u8], &[u8]) -> bool,
    {
        let b = self.pop_bytes(op_name)?;
        let a = self.pop_bytes(op_name)?;
        self.push_bool(f(&a, &b));
        Ok(())
    }

    fn push_num(&mut self, n: i64) {
        self.stack.push(encode_script_num(n));
    }

    fn push_bool(&mut self, value: bool) {
        if value {
            self.push_num(1);
        } else {
            self.stack.push(Vec::new());
        }
    }

    fn pop_num(&mut self, op_name: &str) -> Result<i64, ScriptError> {
        let bytes = self.pop_bytes(op_name)?;
        decode_script_num(&bytes).map_err(|e| match e {
            ScriptError::Runtime(msg) => ScriptError::Runtime(format!("{op_name}: {msg}")),
            other => other,
        })
    }

    fn pop_bytes(&mut self, op_name: &str) -> Result<Vec<u8>, ScriptError> {
        self.stack.pop().ok_or_else(|| {
            ScriptError::Runtime(format!("{op_name}: stack underflow"))
        })
    }

    fn peek_bytes(&self, from_top: usize, op_name: &str) -> Result<&[u8], ScriptError> {
        if from_top >= self.stack.len() {
            return Err(ScriptError::Runtime(format!(
                "{op_name}: stack underflow"
            )));
        }
        Ok(&self.stack[self.stack.len() - 1 - from_top])
    }

    fn require_stack(&self, count: usize, pc: usize, op_name: &str) -> Result<(), ScriptError> {
        if self.stack.len() < count {
            return Err(self.runtime_err(
                pc,
                &format!("{op_name} requires {count} stack items"),
            ));
        }
        Ok(())
    }

    fn runtime_err(&self, pc: usize, msg: &str) -> ScriptError {
        ScriptError::Runtime(format!("pc {}: {}", pc, msg))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_script;
    use crate::script_num::decode_script_num;

    #[test]
    fn executes_simple_addition() {
        let script = parse_script("1 2 OP_ADD").unwrap();
        let mut i = Interpreter::new();
        i.execute(&script).unwrap();
        assert_eq!(i.stack().len(), 1);
        assert_eq!(decode_script_num(&i.stack()[0]).unwrap(), 3);
    }

    #[test]
    fn executes_conditional_branch() {
        let script = parse_script("1 OP_IF 99 OP_ELSE 100 OP_ENDIF").unwrap();
        let mut i = Interpreter::new();
        i.execute(&script).unwrap();
        assert_eq!(decode_script_num(&i.stack()[0]).unwrap(), 99);
    }

    #[test]
    fn hash256_is_32_bytes() {
        let script = parse_script("0x616263 OP_HASH256").unwrap();
        let mut i = Interpreter::new();
        i.execute(&script).unwrap();
        assert_eq!(i.stack().len(), 1);
        assert_eq!(i.stack()[0].len(), 32);
    }
}
