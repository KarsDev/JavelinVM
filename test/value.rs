use std::fmt::{Display, Formatter, Result};
use std::rc::Rc;
use crate::sc::syscalls::SyscallWrapper;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(Rc<String>),
    Char(char),
    Pointer(*mut std::ffi::c_void),
    Array(Rc<Vec<Value>>),
    VMSyscall(SyscallWrapper),
}

impl Value {
    pub fn get_name(&self) -> &str {
        match self {
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Bool(_) => "bool",
            Value::Str(_) => "str",
            Value::Char(_) => "char",
            Value::Pointer(_) => "ptr",
            Value::Array(_) => "array",
            _ => panic!("Invalid value: {:?}", self),
        }
    }

    pub fn clone_ref(&self) -> Self {
        match self {
            Value::Str(s) => Value::Str(Rc::clone(s)),
            Value::Array(a) => Value::Array(Rc::clone(a)),
            Value::VMSyscall(s) => Value::VMSyscall(s.clone()),
            _ => self.fast_copy(),
        }
    }
    
    pub fn fast_copy(&self) -> Self {
        match self {
            Value::Int(i) => Value::Int(*i),
            Value::Float(f) => Value::Float(*f),
            Value::Bool(b) => Value::Bool(*b),
            Value::Char(c) => Value::Char(*c),
            Value::Pointer(p) => Value::Pointer(*p),
            // clone required
            Value::Str(s) => Value::Str(s.clone()),
            Value::Array(a) => Value::Array(a.clone()),
            Value::VMSyscall(s) => Value::VMSyscall(s.clone()),
        }
    }
    
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }
    
    pub fn get_char(&self, index: usize) -> Value {
        match self {
            Value::Str(s) => {
                let ch = s.chars().nth(index).expect("Index out of bounds");
                Value::Char(ch)
            }
            _ => panic!("get_char: not a string"),
        }
    }

    pub fn set_char(&mut self, index: usize, new_char: char) {
        match self {
            Value::Str(s) => {
                let mut chars: Vec<char> = s.chars().collect();
                if index >= chars.len() {
                    panic!("set_char: index out of bounds");
                }
                chars[index] = new_char;
                let new_s: String = chars.into_iter().collect();
                *s = Rc::new(new_s);
            }
            _ => panic!("set_char: not a string"),
        }
    }

    pub fn append(&mut self, other: &Value) {
        match (self, other) {
            (Value::Str(s1), Value::Str(s2)) => {
                let mut owned = String::from(&**s1);
                owned.push_str(&s2);
                *s1 = Rc::new(owned);
            }
            (Value::Str(s1), Value::Char(c)) => {
                let mut owned = String::from(&**s1);
                owned.push(*c);
                *s1 = Rc::new(owned);
            }
            (Value::Str(s1), Value::Int(i)) => {
                let mut owned = String::from(&**s1);
                owned.push_str(&i.to_string());
                *s1 = Rc::new(owned);
            }
            (Value::Str(s1), Value::Float(f)) => {
                let mut owned = String::from(&**s1);
                owned.push_str(&f.to_string());
                *s1 = Rc::new(owned);
            }
            (Value::Str(s1), Value::Bool(b)) => {
                let mut owned = String::from(&**s1);
                owned.push_str(&b.to_string());
                *s1 = Rc::new(owned);
            }
            _ => panic!("append: unsupported types"),
        }
    }

    pub fn get_int_value(&self) -> i64 {
        match self {
            Value::Int(i) => *i,
            _ => panic!("Not an integer"),
        }
    }

    pub fn get_float_value(&self) -> f64 {
        match self {
            Value::Float(f) => *f,
            _ => panic!("Not a float"),
        }
    }

    pub fn get_bool_value(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            _ => panic!("Not a boolean"),
        }
    }

    pub fn get_str_value(&self) -> &str {
        match self {
            Value::Str(s) => s,
            _ => panic!("Not a string"),
        }
    }

    pub fn get_char_value(&self) -> &char {
        match self {
            Value::Char(c) => c,
            _ => panic!("Not a char"),
        }
    }

    pub fn get_array_value(&self) -> &Vec<Value> {
        match self {
            Value::Array(arr) => arr,
            _ => panic!("Not an array"),
        }
    }
}

pub fn get_value_type(val: &str) -> Value {
    match val.to_lowercase().as_str() {
        "int" => Value::Int(0),
        "float" => Value::Float(0f64),
        "bool" => Value::Bool(false),
        "str" => Value::Str(Rc::new("".to_string())),
        "char" => Value::Char('\0'),
        "ptr" => Value::Pointer(0usize as *mut std::ffi::c_void),
        "arr" => Value::Array(Rc::new(vec![])),
        _ => panic!("Invalid value: {:?}", val),
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Value::Int(i) => write!(f, "{}", i),
            Value::Float(fl) => write!(f, "{}", fl),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Str(s) => write!(f, "{}", s),
            Value::Char(c) => write!(f, "{}", c),
            Value::Pointer(p) => write!(f, "{:p}", p),
            Value::Array(arr) => {
                write!(f, "[")?;
                for (i, val) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", val)?;
                }
                write!(f, "]")
            }
            _ => panic!("Invalid value: {:?}", self),
        }
    }
}
