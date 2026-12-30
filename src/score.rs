//! Validate the structural forms that Fermata's permissive parser can skip.

use anyhow::{Context, Result, ensure};
use fermata::ir::ScorePartwise;
use fermata::sexpr::Sexpr;

fn lists(items: &[Sexpr]) -> impl Iterator<Item = &Sexpr> {
    items.iter().skip(1).filter(|item| item.as_list().is_some())
}

fn body(expr: &Sexpr) -> Result<&[Sexpr]> {
    expr.as_list().context("expected a list")
}

pub(crate) fn compile(source: &str) -> Result<ScorePartwise> {
    // Keep Fermata's source spans for syntax and semantic errors.
    let ir = fermata::lang::compile_with_key_policy(source, fermata::KeyPolicy::ExplicitOnly)?;
    let expr = fermata::sexpr::parse(source)?;
    let ast = fermata::lang::score::parse_score_from_sexpr(&expr)?;
    ensure!(
        !ast.parts.is_empty(),
        "score must contain at least one part"
    );
    let parts: Vec<_> = lists(body(&expr)?).collect();
    ensure!(parts.len() == ast.parts.len(), "unrecognized score form");
    for (part, parsed) in parts.into_iter().zip(&ast.parts) {
        let measures: Vec<_> = lists(body(part)?).collect();
        ensure!(
            measures.len() == parsed.measures.len(),
            "unrecognized part form"
        );
        for (measure, parsed) in measures.into_iter().zip(&parsed.measures) {
            let items = body(measure)?;
            ensure!(
                items.len().saturating_sub(1) == parsed.content.len(),
                "unrecognized measure form or shorthand"
            );
        }
    }
    ensure!(!ir.parts.is_empty(), "score must contain at least one part");
    Ok(ir)
}
