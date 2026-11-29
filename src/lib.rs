//! excalc: a portable expression calculator, usable as a library, CLI, or
//! (eventually) an MCP tool for AI coding agents.
//!
//! ```
//! use excalc::evaluate;
//! assert_eq!(evaluate("2 + 2 * 3").unwrap(), 8.0);
//! ```

pub mod ast;
pub mod error;
pub mod eval;
pub mod functions;
pub mod lexer;
pub mod parser;
pub mod repl;

pub use error::{CalcError, CalcResult};
pub use eval::Value;

/// Parses and evaluates an expression or `;`/newline-separated sequence of
/// statements (see [`ast::Stmt`]), returning the value of the last
/// statement, which may be a plain number or (for `hex`/`oct`/`bin`) a
/// formatted string. Variables assigned with `name := expr` are visible to
/// later statements but don't persist beyond this single call.
pub fn evaluate_value(input: &str) -> CalcResult<Value> {
    let stmts = parser::parse_program(input)?;
    let mut ctx = eval::Context::new();
    eval::eval_program(&stmts, &mut ctx)
}

/// Like [`evaluate_value`], but evaluates against a caller-supplied
/// [`eval::Context`] so variable assignments persist across multiple calls
/// (used by the REPL to keep variables alive between lines).
pub fn evaluate_value_with_context(input: &str, ctx: &mut eval::Context) -> CalcResult<Value> {
    let stmts = parser::parse_program(input)?;
    eval::eval_program(&stmts, ctx)
}

/// Like [`evaluate_value`], but pre-formats the result to a `String`,
/// echoing back whichever `,`/`_` thousands-grouping separator and/or
/// `$`/`£`/`€`/`¥` currency symbol (if any) `input`'s number literals
/// used — e.g. `1,000 + 1` evaluates to `1,001`, `1_000 + 1` to `1_001`,
/// `$1 + 10` to `$11`, and plain input is formatted plainly. If multiple
/// different separators/currencies appear, the first one of each
/// encountered wins; math involving different currencies isn't tracked or
/// rejected, only the first symbol seen anywhere is echoed back.
pub fn evaluate_value_formatted(input: &str) -> CalcResult<String> {
    let (stmts, format) = parser::parse_program_with_number_format(input)?;
    let mut ctx = eval::Context::new();
    let value = eval::eval_program(&stmts, &mut ctx)?;
    Ok(eval::format_value(&value, format))
}

/// Like [`evaluate_value_formatted`], but evaluates against a
/// caller-supplied [`eval::Context`] (used by the REPL).
pub fn evaluate_value_with_context_formatted(
    input: &str,
    ctx: &mut eval::Context,
) -> CalcResult<String> {
    let (stmts, format) = parser::parse_program_with_number_format(input)?;
    let value = eval::eval_program(&stmts, ctx)?;
    Ok(eval::format_value(&value, format))
}

/// Like [`evaluate_value`], but requires the result to be a plain number,
/// erroring with [`CalcError::NotANumber`] if the expression is (or ends
/// in) a text result such as `hex(255)`.
pub fn evaluate(input: &str) -> CalcResult<f64> {
    match evaluate_value(input)? {
        Value::Number(n) => Ok(n),
        Value::Text(_) => Err(CalcError::NotANumber),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatted_evaluation_echoes_comma_separator() {
        assert_eq!(evaluate_value_formatted("1,000 + 1").unwrap(), "1,001");
    }

    #[test]
    fn formatted_evaluation_echoes_underscore_separator() {
        assert_eq!(evaluate_value_formatted("1_000 + 1").unwrap(), "1_001");
    }

    #[test]
    fn formatted_evaluation_first_separator_wins() {
        // "," appears first in the input, so it's used for the output even
        // though "_" also appears later.
        assert_eq!(evaluate_value_formatted("1,000 + 1_000").unwrap(), "2,000");
    }

    #[test]
    fn formatted_evaluation_ungrouped_input_is_plain() {
        assert_eq!(evaluate_value_formatted("1000 + 1").unwrap(), "1001");
    }

    #[test]
    fn formatted_evaluation_echoes_dollar_currency() {
        assert_eq!(evaluate_value_formatted("$1 + 10").unwrap(), "$11");
    }

    #[test]
    fn formatted_evaluation_echoes_pound_currency() {
        assert_eq!(evaluate_value_formatted("£1 + 10").unwrap(), "£11");
    }

    #[test]
    fn formatted_evaluation_currency_with_grouping() {
        assert_eq!(evaluate_value_formatted("$1,000 + 234").unwrap(), "$1,234");
    }

    #[test]
    fn formatted_evaluation_mixed_currencies_use_first_no_error() {
        // Math across different currency symbols isn't tracked or
        // rejected; only the first symbol seen anywhere is echoed back.
        assert_eq!(evaluate_value_formatted("$1 + £2").unwrap(), "$3");
    }

    #[test]
    fn formatted_evaluation_with_context_persists_variables() {
        // The grouping separator is detected per call (per REPL line), not
        // persisted in the context, so only lines that themselves contain a
        // grouped literal get grouped output.
        let mut ctx = eval::Context::new();
        assert_eq!(
            evaluate_value_with_context_formatted("x := 1,000", &mut ctx).unwrap(),
            "1,000"
        );
        assert_eq!(
            evaluate_value_with_context_formatted("x + 1", &mut ctx).unwrap(),
            "1001"
        );
        assert_eq!(
            evaluate_value_with_context_formatted("x + 1,000", &mut ctx).unwrap(),
            "2,000"
        );
    }

    #[test]
    fn basic_arithmetic() {
        assert_eq!(evaluate("2 + 2").unwrap(), 4.0);
        assert_eq!(evaluate("2 + 2 * 3").unwrap(), 8.0);
        assert_eq!(evaluate("(2 + 2) * 3").unwrap(), 12.0);
        assert_eq!(evaluate("10 / 4").unwrap(), 2.5);
        assert_eq!(evaluate("2 - 3 - 4").unwrap(), -5.0);
    }

    #[test]
    fn unary_minus_and_power_precedence() {
        // Conventional precedence: unary minus binds looser than power.
        assert_eq!(evaluate("-2^2").unwrap(), -4.0);
        assert_eq!(evaluate("(-2)^2").unwrap(), 4.0);
        assert_eq!(evaluate("2^3^2").unwrap(), 512.0); // right-assoc: 2^(3^2)
    }

    #[test]
    fn root_operator() {
        // n \ x = n-th root of x
        assert!((evaluate("2 \\ 9").unwrap() - 3.0).abs() < 1e-9);
        assert!((evaluate("3 \\ 27").unwrap() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn postfix_factorial_and_percent() {
        assert_eq!(evaluate("5!").unwrap(), 120.0);
        assert_eq!(evaluate("0!").unwrap(), 1.0);
        assert_eq!(evaluate("50%").unwrap(), 0.5);
        assert_eq!(evaluate("100 * 50%").unwrap(), 50.0);
    }

    #[test]
    fn mod_operator() {
        assert_eq!(evaluate("10 mod 3").unwrap(), 1.0);
    }

    #[test]
    fn constants() {
        assert!((evaluate("pi").unwrap() - std::f64::consts::PI).abs() < 1e-12);
        assert!((evaluate("e").unwrap() - std::f64::consts::E).abs() < 1e-12);
    }

    #[test]
    fn variable_assignment() {
        assert_eq!(evaluate("x := 5; x * 2").unwrap(), 10.0);
        assert_eq!(evaluate("x := 5\ny := x^2 + 1\ny").unwrap(), 26.0);
        // Assignment is a statement, not an expression: its value is the
        // assigned value when it's the last (or only) statement.
        assert_eq!(evaluate("x := 41 + 1").unwrap(), 42.0);
    }

    #[test]
    fn variable_assignment_errors() {
        assert_eq!(
            evaluate("x + 1"),
            Err(CalcError::UnknownVariable("x".to_string()))
        );
        assert_eq!(
            evaluate("pi := 5"),
            Err(CalcError::ReservedIdentifier("pi".to_string()))
        );
        assert_eq!(
            evaluate("e := 5"),
            Err(CalcError::ReservedIdentifier("e".to_string()))
        );
    }

    #[test]
    fn trig_functions() {
        assert!((evaluate("sin(0)").unwrap()).abs() < 1e-12);
        assert!((evaluate("cos(0)").unwrap() - 1.0).abs() < 1e-12);
        assert!((evaluate("sqrt(16)").unwrap() - 4.0).abs() < 1e-12);
        assert!((evaluate("ln(e)").unwrap() - 1.0).abs() < 1e-9);
        assert!((evaluate("log(100)").unwrap() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn statistics_functions() {
        assert_eq!(evaluate("sum(1, 2, 3, 4)").unwrap(), 10.0);
        assert_eq!(evaluate("average(2, 4, 6)").unwrap(), 4.0);
        assert_eq!(evaluate("max(3, 7, 2)").unwrap(), 7.0);
        assert_eq!(evaluate("min(3, 7, 2)").unwrap(), 2.0);
        assert_eq!(evaluate("product(2, 3, 4)").unwrap(), 24.0);
        assert_eq!(evaluate("binom(5, 2)").unwrap(), 10.0);
    }

    #[test]
    fn errors() {
        assert_eq!(evaluate("1 / 0"), Err(CalcError::DivisionByZero));
        assert!(matches!(
            evaluate("sqrt(-1)"),
            Err(CalcError::DomainError(_))
        ));
        assert!(matches!(
            evaluate("nonsense(1)"),
            Err(CalcError::UnknownFunction(_))
        ));
        assert!(matches!(
            evaluate("2 +"),
            Err(CalcError::ExpectedToken { .. })
        ));
    }

    #[test]
    fn base_conversion_functions() {
        assert_eq!(
            evaluate_value("hex(255)").unwrap(),
            Value::Text("0xff".to_string())
        );
        assert_eq!(
            evaluate_value("oct(8)").unwrap(),
            Value::Text("0o10".to_string())
        );
        assert_eq!(
            evaluate_value("bin(10)").unwrap(),
            Value::Text("0b1010".to_string())
        );
    }

    #[test]
    fn factor_returns_text_that_evaluates_back_to_its_input() {
        assert_eq!(
            evaluate_value("factor(360)").unwrap(),
            Value::Text("2^3 * 3^2 * 5".to_string())
        );
        assert_eq!(
            evaluate_value("FACTOR(6 * 7)").unwrap(),
            Value::Text("2 * 3 * 7".to_string())
        );
        for n in [2u64, 12, 360, 1024, 561, 999_999_000_001] {
            let Value::Text(text) = evaluate_value(&format!("factor({n})")).unwrap() else {
                panic!("factor({n}) should return text");
            };
            assert_eq!(evaluate(&text).unwrap(), n as f64, "{text}");
        }
        assert_eq!(evaluate("factor(12) + 1"), Err(CalcError::NotANumber));
        assert_eq!(
            evaluate_value("factor(0)"),
            Err(CalcError::DomainError("factor".to_string()))
        );
        assert!(matches!(
            evaluate_value("factor(1, 2)"),
            Err(CalcError::WrongArgCount { .. })
        ));
    }

    #[test]
    fn base_conversion_result_cannot_be_used_numerically() {
        assert_eq!(evaluate("hex(255)"), Err(CalcError::NotANumber));
        assert_eq!(evaluate("1 + hex(255)"), Err(CalcError::NotANumber));
    }
}
