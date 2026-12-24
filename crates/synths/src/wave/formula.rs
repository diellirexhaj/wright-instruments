//! Reads formulas like `sin(x + t * sin(3*x))` that the player types for a wave.
//!
//! `x` runs from 0 to 1 along the wave, `t` from 0 to 1 along the table, `y` is what is there
//! already, and angles are whole turns: `sin(x)` is one plain wave.

use crate::kit::frac;
use wright_dsp::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Number(f32),
    X,
    T,
    Y,
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Call(usize),
}

/// Names of the functions and how many values they take.
const CALLS: &[(&str, usize)] = &[
    ("sin", 1),
    ("cos", 1),
    ("tri", 1),
    ("saw", 1),
    ("square", 1),
    ("pulse", 2),
    ("abs", 1),
    ("sign", 1),
    ("floor", 1),
    ("round", 1),
    ("frac", 1),
    ("sqrt", 1),
    ("exp", 1),
    ("log", 1),
    ("tanh", 1),
    ("min", 2),
    ("max", 2),
    ("pow", 2),
    ("clip", 1),
    ("fold", 1),
    ("noise", 1),
    ("mix", 3),
    ("if", 3),
];

/// A formula, ready to be worked out: every step takes its values from a stack.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula(Vec<Step>);

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
    out: Vec<Step>,
    deep: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> u8 {
        while self.text.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
        self.text.get(self.at).copied().unwrap_or(0)
    }

    fn take(&mut self, c: u8) -> bool {
        let yes = self.peek() == c;
        self.at += yes as usize;
        yes
    }

    fn wrong<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} at place {}", self.at + 1))
    }

    fn sum(&mut self) -> Result<(), String> {
        self.deep += 1;
        if self.deep > 40 {
            return self.wrong("Too many brackets");
        }
        self.product()?;
        loop {
            if self.take(b'+') {
                self.product()?;
                self.out.push(Step::Add);
            } else if self.take(b'-') {
                self.product()?;
                self.out.push(Step::Sub);
            } else {
                self.deep -= 1;
                return Ok(());
            }
        }
    }

    fn product(&mut self) -> Result<(), String> {
        self.sign()?;
        loop {
            let step = match self.peek() {
                b'*' => Step::Mul,
                b'/' => Step::Div,
                b'%' => Step::Mod,
                // 2x and 3(…) are products too.
                c if c.is_ascii_alphabetic() || c == b'(' => {
                    self.sign()?;
                    self.out.push(Step::Mul);
                    continue;
                }
                _ => return Ok(()),
            };
            self.at += 1;
            self.sign()?;
            self.out.push(step);
        }
    }

    fn sign(&mut self) -> Result<(), String> {
        if self.take(b'-') {
            self.sign()?;
            self.out.push(Step::Neg);
            return Ok(());
        }
        self.value()?;
        if self.take(b'^') {
            self.sign()?;
            self.out.push(Step::Pow);
        }
        Ok(())
    }

    fn value(&mut self) -> Result<(), String> {
        let c = self.peek();
        let start = self.at;
        if c.is_ascii_digit() || c == b'.' {
            while self.text.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
                self.at += 1;
            }
            let n = std::str::from_utf8(&self.text[start..self.at]).ok().and_then(|n| n.parse().ok());
            let Some(n) = n else {
                return self.wrong("This is not a number");
            };
            self.out.push(Step::Number(n));
        } else if self.take(b'(') {
            self.sum()?;
            if !self.take(b')') {
                return self.wrong("A bracket is not closed");
            }
        } else if c.is_ascii_alphabetic() {
            while self.text.get(self.at).is_some_and(u8::is_ascii_alphabetic) {
                self.at += 1;
            }
            let name = String::from_utf8_lossy(&self.text[start..self.at]).to_lowercase();
            match name.as_str() {
                "x" => self.out.push(Step::X),
                "t" => self.out.push(Step::T),
                "y" => self.out.push(Step::Y),
                "pi" => self.out.push(Step::Number(std::f32::consts::PI)),
                _ => {
                    let Some(k) = CALLS.iter().position(|c| c.0 == name) else {
                        return Err(format!("{name} is not known"));
                    };
                    if !self.take(b'(') {
                        return self.wrong("A bracket is missing");
                    }
                    for j in 0..CALLS[k].1 {
                        if j > 0 && !self.take(b',') {
                            return Err(format!("{name} needs {} values", CALLS[k].1));
                        }
                        self.sum()?;
                    }
                    if !self.take(b')') {
                        return self.wrong("A bracket is not closed");
                    }
                    self.out.push(Step::Call(k));
                }
            }
        } else {
            return self.wrong("Something is missing");
        }
        Ok(())
    }
}

impl Formula {
    pub fn read(text: &str) -> Result<Self, String> {
        let mut r = Reader { text: text.as_bytes(), at: 0, out: Vec::new(), deep: 0 };
        r.sum()?;
        if r.peek() != 0 {
            return r.wrong("This does not belong here");
        }
        Ok(Self(r.out))
    }

    pub fn at(&self, x: f32, t: f32, y: f32) -> f32 {
        let mut s: Vec<f32> = Vec::with_capacity(16);
        for step in &self.0 {
            let mut pop = || s.pop().unwrap_or(0.0);
            let v = match *step {
                Step::Number(n) => n,
                Step::X => x,
                Step::T => t,
                Step::Y => y,
                Step::Neg => -pop(),
                Step::Call(k) => {
                    let n = CALLS[k].1;
                    let mut a = [0f32; 3];
                    for j in (0..n).rev() {
                        a[j] = pop();
                    }
                    let [a, b, c] = a;
                    let tau = std::f32::consts::TAU;
                    match k {
                        0 => (a * tau).sin(),
                        1 => (a * tau).cos(),
                        2 => 1.0 - 4.0 * (frac(a + 0.25) - 0.5).abs(),
                        3 => 1.0 - 2.0 * frac(a),
                        4 => {
                            if frac(a) < 0.5 {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        5 => {
                            if frac(a) < b {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        6 => a.abs(),
                        7 => a.signum(),
                        8 => a.floor(),
                        9 => a.round(),
                        10 => frac(a),
                        11 => a.max(0.0).sqrt(),
                        12 => a.min(60.0).exp(),
                        13 => a.max(1e-9).ln(),
                        14 => a.tanh(),
                        15 => a.min(b),
                        16 => a.max(b),
                        17 => a.abs().powf(b) * if a < 0.0 && b % 2.0 != 0.0 { -1.0 } else { 1.0 },
                        18 => a.clamp(-1.0, 1.0),
                        19 => (a * 0.25 * tau).sin(),
                        20 => {
                            let mut r = Rng::new((a * 4096.0) as i32 as u32 ^ 0x5bd1);
                            r.bits();
                            r.both()
                        }
                        21 => a + (b - a) * c,
                        _ => {
                            if a > 0.0 {
                                b
                            } else {
                                c
                            }
                        }
                    }
                }
                two => {
                    let (b, a) = (pop(), pop());
                    match two {
                        Step::Add => a + b,
                        Step::Sub => a - b,
                        Step::Mul => a * b,
                        Step::Div => a / if b.abs() < 1e-9 { 1e-9 } else { b },
                        Step::Mod => {
                            if b == 0.0 {
                                0.0
                            } else {
                                a.rem_euclid(b)
                            }
                        }
                        _ => {
                            if a < 0.0 && b.fract() != 0.0 {
                                0.0
                            } else {
                                a.powf(b)
                            }
                        }
                    }
                }
            };
            s.push(v);
        }
        let y = s.pop().unwrap_or(0.0);
        if y.is_finite() { y.clamp(-1e3, 1e3) } else { 0.0 }
    }
}

/// Formulas to start from, and what they make.
pub const EXAMPLES: &[(&str, &str)] = &[
    ("Sine", "sin(x)"),
    ("Sine bends itself", "sin(x + t*sin(x))"),
    ("Five against one", "sin(x + 0.6t*sin(5x))"),
    ("Hard sync", "saw(x*(1 + 7t))"),
    ("Pulse width", "pulse(x, 0.5 - 0.45t)"),
    ("Folded", "fold(sin(x)*(1 + 6t))"),
    ("Two octaves", "mix(sin(x), sin(4x), t)"),
    ("Voice", "sin(x*(4 + 6t))*(1 - x)"),
    ("Steps", "round(sin(x)*(12 - 10t))/(12 - 10t)"),
    ("Rough", "sin(x) + t*noise(x)"),
    ("Drive what is there", "tanh(y*(1 + 8t))"),
    ("Fold what is there", "fold(y*(1 + 5t))"),
    ("Turn it over at the end", "y*(1 - 2t)"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_calculates_like_a_pupil() {
        let at = |f: &str, x: f32, t: f32| Formula::read(f).unwrap().at(x, t, 0.5);
        for (text, x, t, want) in [
            ("1 + 2*3", 0.0, 0.0, 7.0),
            ("(1+2)*3", 0.0, 0.0, 9.0),
            ("2^3^2", 0.0, 0.0, 512.0),
            ("-2^2", 0.0, 0.0, -4.0),
            ("2x + 3t", 0.5, 1.0, 4.0),
            ("10 - 4 - 3", 0.0, 0.0, 3.0),
            ("7 % 4", 0.0, 0.0, 3.0),
            ("sin(x)", 0.25, 0.0, 1.0),
            ("mix(1, 3, t)", 0.0, 0.5, 2.0),
            ("if(x - 0.5, 1, -1)", 0.7, 0.0, 1.0),
            ("y*4", 0.0, 0.0, 2.0),
            ("max(1, min(5, 3))", 0.0, 0.0, 3.0),
            ("1/0*0", 0.0, 0.0, 0.0),
            ("saw(0.25)", 0.0, 0.0, 0.5),
        ] {
            assert!((at(text, x, t) - want).abs() < 1e-3, "{text} is {} and not {want}", at(text, x, t));
        }
        for bad in ["", "1 +", "sin x", "foo(x)", "(1", "1)", "mix(1,2)", "1..2", "x $ 2", &"(".repeat(500)] {
            assert!(Formula::read(bad).is_err(), "{bad:?}");
        }
        for (name, f) in EXAMPLES {
            assert!(Formula::read(f).is_ok(), "{name}");
        }
    }
}
