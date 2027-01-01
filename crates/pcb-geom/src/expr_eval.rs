//! Unit-aware infix dimension & parameter expression evaluator backed by `oxide_expr`
//! (zero external deps, pure Rust): supports `"2.54mm + 12mil"`, `"1.6mm + 2*0.035mm"`,
//! `"1in"`, `"sqrt(2) * 5mm"`, etc., with dimensional checking (`Length(1)` vs `Angle`).

use oxide_expr::{
    eval_dimensioned, eval_math, parse_expr, AngleMode, Dim, DimEnv, DimError, Dimensioned,
    ParseOptions, UnitTable,
};
use std::ops::Range;

/// Evaluate an EDA length expression into millimetres (`f64`).
///
/// Bare numbers are interpreted as millimetres. Explicit suffixes (`mm`, `cm`, `m`,
/// `in`, `mil`, `um`, etc.) are converted to millimetres using `oxide_expr`'s unit table.
pub fn eval_length_mm(input: &str) -> Result<f64, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty dimension expression".to_string());
    }
    let expr = parse_expr(trimmed, ParseOptions::entry(UnitTable::Length, false))
        .map_err(|e| format!("{e:?}"))?;
    let mut env = MmEnv;
    let res = eval_dimensioned(&expr, &mut env, true).map_err(|e| e.0)?;
    match res.dim {
        Dim::Length(1) | Dim::Plain => Ok(res.value),
        Dim::Length(n) => Err(format!("expected length, got length^{n}")),
        Dim::Angle => Err("expected length or scalar, got angle".to_string()),
    }
}

#[derive(Debug)]
struct ExprErr(String);

impl From<DimError> for ExprErr {
    fn from(e: DimError) -> Self {
        Self(format!("{:?}", e.kind))
    }
}

struct MmEnv;

impl DimEnv for MmEnv {
    type Error = ExprErr;

    fn plain_length_mm(&self) -> f64 {
        1.0
    }

    fn inch_mark_mm(&self) -> f64 {
        25.4
    }

    fn plain_angle_rad(&self) -> f64 {
        std::f64::consts::PI / 180.0
    }

    fn resolve_ident(&mut self, name: &str, _span: Range<usize>) -> Result<Dimensioned, ExprErr> {
        match name.to_ascii_lowercase().as_str() {
            "pi" => Ok(Dimensioned {
                value: std::f64::consts::PI,
                dim: Dim::Plain,
            }),
            _ => Err(ExprErr(format!("unknown identifier '{name}'"))),
        }
    }

    fn resolve_var(&mut self, name: &str, _span: Range<usize>) -> Result<Dimensioned, ExprErr> {
        Err(ExprErr(format!("unknown variable '{name}'")))
    }

    fn resolve_ans(&mut self, _span: Range<usize>) -> Result<Dimensioned, ExprErr> {
        Err(ExprErr("no previous answer".to_string()))
    }

    fn call(
        &mut self,
        name: &str,
        args: &[Dimensioned],
        _span: Range<usize>,
    ) -> Result<Dimensioned, ExprErr> {
        let vals: Vec<f64> = args.iter().map(|a| a.value).collect();
        let value = eval_math(name, &vals, AngleMode::Degrees).map_err(|e| ExprErr(format!("{e:?}")))?;
        Ok(Dimensioned {
            value,
            dim: Dim::Plain,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_mixed_eda_length_expressions() {
        assert!((eval_length_mm("2.54mm").unwrap() - 2.54).abs() < 1e-9);
        assert!((eval_length_mm("100mil").unwrap() - 2.54).abs() < 1e-9);
        assert!((eval_length_mm("1in").unwrap() - 25.4).abs() < 1e-9);
        assert!((eval_length_mm("1.6mm + 2 * 35um").unwrap() - 1.67).abs() < 1e-9);
        assert!((eval_length_mm("2.54mm + 10mil").unwrap() - 2.794).abs() < 1e-9);
        assert!((eval_length_mm("5").unwrap() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_angle_where_length_expected() {
        assert!(eval_length_mm("45deg").is_err());
    }
}
