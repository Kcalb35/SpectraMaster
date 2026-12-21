use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formula {
    #[serde(default)]
    pub c: i32,
    #[serde(default)]
    pub h: i32,
    #[serde(default)]
    pub o: i32,
    #[serde(default)]
    pub n: i32,
    #[serde(default)]
    pub f: i32,
    #[serde(default)]
    pub si: i32,
    #[serde(default)]
    pub p: i32,
    #[serde(default)]
    pub s: i32,
    #[serde(default)]
    pub cl: i32,
    #[serde(default)]
    pub br: i32,
    #[serde(default)]
    pub i: i32,
}

impl Formula {
    pub fn is_valid(&self) -> bool {
        self.c >= 0
            && self.h >= 0
            && self.o >= 0
            && self.n >= 0
            && self.f >= 0
            && self.si >= 0
            && self.p >= 0
            && self.s >= 0
            && self.cl >= 0
            && self.br >= 0
            && self.i >= 0
    }

    pub fn is_zero(&self) -> bool {
        self.c == 0
            && self.h == 0
            && self.o == 0
            && self.n == 0
            && self.f == 0
            && self.si == 0
            && self.p == 0
            && self.s == 0
            && self.cl == 0
            && self.br == 0
            && self.i == 0
    }

    pub fn to_canonical_string(&self) -> String {
        if self.is_zero() {
            return String::new();
        }
        let pairs = [
            ("C", self.c),
            ("H", self.h),
            ("O", self.o),
            ("N", self.n),
            ("F", self.f),
            ("Si", self.si),
            ("P", self.p),
            ("S", self.s),
            ("Cl", self.cl),
            ("Br", self.br),
            ("I", self.i),
        ];
        let mut out = String::new();
        for (sym, count) in pairs {
            if count > 0 {
                out.push_str(sym);
                if count > 1 {
                    let _ = write!(out, "{count}");
                }
            }
        }
        out
    }

    fn add_element(&mut self, sym: &str, count: i32) -> Result<(), String> {
        let slot = match sym {
            "C" => &mut self.c,
            "H" => &mut self.h,
            "O" => &mut self.o,
            "N" => &mut self.n,
            "F" => &mut self.f,
            "Si" => &mut self.si,
            "P" => &mut self.p,
            "S" => &mut self.s,
            "Cl" => &mut self.cl,
            "Br" => &mut self.br,
            "I" => &mut self.i,
            _ => return Err(format!("不支持的元素符号: {sym}")),
        };
        *slot = slot
            .checked_add(count)
            .ok_or_else(|| format!("元素 {sym} 数量溢出"))?;
        Ok(())
    }

    /// Parses molecular formulas like `C7H14O`, `c6h5cl`, or `CH3COOH`.
    /// When the input contains any uppercase ASCII letter, matching is case-sensitive
    /// (`Si` != `SI`). When all letters are lowercase, `si`, `cl`, `br` are matched first.
    pub fn parse(input: &str) -> Result<Self, String> {
        let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.is_empty() {
            return Err("分子式不能为空".to_string());
        }
        if !cleaned.is_ascii() {
            return Err("分子式仅支持英文字母和数字".to_string());
        }

        let has_upper = cleaned.bytes().any(|b| b.is_ascii_uppercase());
        let bytes = cleaned.as_bytes();
        let mut idx = 0;
        let mut formula = Self::default();

        while idx < bytes.len() {
            let sym = if has_upper {
                if !bytes[idx].is_ascii_uppercase() {
                    return Err(format!("无法解析分子式位置 {}: '{}'", idx + 1, &cleaned[idx..]));
                }
                if idx + 1 < bytes.len() && bytes[idx + 1].is_ascii_lowercase() {
                    let two = &cleaned[idx..idx + 2];
                    match two {
                        "Si" | "Cl" | "Br" => {
                            idx += 2;
                            two
                        }
                        _ => return Err(format!("不支持的元素符号: {two}")),
                    }
                } else {
                    let one = &cleaned[idx..idx + 1];
                    match one {
                        "C" | "H" | "O" | "N" | "F" | "P" | "S" | "I" => {
                            idx += 1;
                            one
                        }
                        _ => return Err(format!("不支持的元素符号: {one}")),
                    }
                }
            } else {
                if !bytes[idx].is_ascii_lowercase() {
                    return Err(format!("无法解析分子式位置 {}: '{}'", idx + 1, &cleaned[idx..]));
                }
                if idx + 1 < bytes.len() && bytes[idx + 1].is_ascii_lowercase() {
                    match &cleaned[idx..idx + 2] {
                        "si" => {
                            idx += 2;
                            "Si"
                        }
                        "cl" => {
                            idx += 2;
                            "Cl"
                        }
                        "br" => {
                            idx += 2;
                            "Br"
                        }
                        _ => match &cleaned[idx..idx + 1] {
                            "c" => {
                                idx += 1;
                                "C"
                            }
                            "h" => {
                                idx += 1;
                                "H"
                            }
                            "o" => {
                                idx += 1;
                                "O"
                            }
                            "n" => {
                                idx += 1;
                                "N"
                            }
                            "f" => {
                                idx += 1;
                                "F"
                            }
                            "p" => {
                                idx += 1;
                                "P"
                            }
                            "s" => {
                                idx += 1;
                                "S"
                            }
                            "i" => {
                                idx += 1;
                                "I"
                            }
                            other => return Err(format!("不支持的元素符号: {other}")),
                        },
                    }
                } else {
                    match &cleaned[idx..idx + 1] {
                        "c" => {
                            idx += 1;
                            "C"
                        }
                        "h" => {
                            idx += 1;
                            "H"
                        }
                        "o" => {
                            idx += 1;
                            "O"
                        }
                        "n" => {
                            idx += 1;
                            "N"
                        }
                        "f" => {
                            idx += 1;
                            "F"
                        }
                        "p" => {
                            idx += 1;
                            "P"
                        }
                        "s" => {
                            idx += 1;
                            "S"
                        }
                        "i" => {
                            idx += 1;
                            "I"
                        }
                        other => return Err(format!("不支持的元素符号: {other}")),
                    }
                }
            };

            let num_start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                idx += 1;
            }
            let count = if num_start == idx {
                1
            } else {
                cleaned[num_start..idx]
                    .parse::<i32>()
                    .map_err(|_| format!("元素 {sym} 数量无效"))?
            };
            if count < 0 {
                return Err(format!("元素 {sym} 数量不能为负数"));
            }
            formula.add_element(sym, count)?;
        }

        Ok(formula)
    }
}

#[cfg(test)]
mod tests {
    use super::Formula;

    #[test]
    fn parse_standard_formula() {
        let f = Formula::parse("C7H14O").unwrap();
        assert_eq!(f.c, 7);
        assert_eq!(f.h, 14);
        assert_eq!(f.o, 1);
        assert_eq!(f.to_canonical_string(), "C7H14O");
    }

    #[test]
    fn parse_lowercase_with_two_letter_elements() {
        let f = Formula::parse("c6h5cl").unwrap();
        assert_eq!(f.c, 6);
        assert_eq!(f.h, 5);
        assert_eq!(f.cl, 1);
        assert_eq!(f.to_canonical_string(), "C6H5Cl");

        let f2 = Formula::parse("c4h12si").unwrap();
        assert_eq!(f2.c, 4);
        assert_eq!(f2.h, 12);
        assert_eq!(f2.si, 1);
        assert_eq!(f2.to_canonical_string(), "C4H12Si");

        let f3 = Formula::parse("c2h4brcl").unwrap();
        assert_eq!(f3.br, 1);
        assert_eq!(f3.cl, 1);
    }

    #[test]
    fn parse_repeated_elements_and_whitespace() {
        let f = Formula::parse(" CH3 COOH ").unwrap();
        assert_eq!(f.c, 2);
        assert_eq!(f.h, 4);
        assert_eq!(f.o, 2);
        assert_eq!(f.to_canonical_string(), "C2H4O2");
    }

    #[test]
    fn distinguish_si_vs_sulfur_iodine() {
        let si = Formula::parse("SiH4").unwrap();
        assert_eq!(si.si, 1);
        assert_eq!(si.s, 0);
        assert_eq!(si.i, 0);

        let s_i = Formula::parse("SI").unwrap();
        assert_eq!(s_i.si, 0);
        assert_eq!(s_i.s, 1);
        assert_eq!(s_i.i, 1);
        assert_eq!(s_i.to_canonical_string(), "SI");
    }

    #[test]
    fn zero_formula_and_invalid_inputs() {
        let z = Formula::parse("C0H0").unwrap();
        assert!(z.is_zero());
        assert_eq!(z.to_canonical_string(), "");

        assert!(Formula::parse("").is_err());
        assert!(Formula::parse("C7H14X").is_err());
        assert!(Formula::parse("123").is_err());
        assert!(Formula::parse("C7H-1").is_err());
    }
}
