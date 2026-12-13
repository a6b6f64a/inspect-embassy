//! Plain-text rendering of the future trees, for use without a terminal.

use std::fmt::Write;

use crate::model::{
    async_fn::AsyncFnValue,
    future::{FutureValue, FutureValueKind},
    task_pool::{TaskPoolValue, TaskValue},
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn async_fn(out: &mut String, value: &AsyncFnValue, ty: &str, depth: usize) {
    let pad = "  ".repeat(depth);
    match &value.state_value {
        Ok(state) => {
            let at = state.state.source.as_ref().map(|s| format!(" ({s})")).unwrap_or_default();
            let _ = writeln!(out, "{pad}fn {ty} @ {}{at}", state.state.name);
            if let Some(awaitee) = &state.awaitee {
                future(out, awaitee, depth + 1);
            }
        }
        Err((discriminant, bytes)) => {
            let _ = writeln!(
                out,
                "{pad}fn {ty} @ <invalid discriminant {discriminant}> bytes={}",
                hex(bytes)
            );
        }
    }
}

fn future(out: &mut String, value: &FutureValue, depth: usize) {
    let pad = "  ".repeat(depth);
    match &value.kind {
        FutureValueKind::AsyncFn(f) => async_fn(out, f, &value.ty.to_string(), depth),
        FutureValueKind::SelectValue(s) => {
            let _ = writeln!(out, "{pad}select of {}:", s.awaitees.len());
            for a in s.awaitees.iter() {
                future(out, a, depth + 1);
            }
        }
        FutureValueKind::JoinValue(j) => {
            let _ = writeln!(out, "{pad}join of {}:", j.awaitees.len());
            for a in j.awaitees.iter() {
                future(out, a, depth + 1);
            }
        }
        FutureValueKind::Unknown(bytes) => {
            let _ = writeln!(out, "{pad}{} bytes={}", value.ty, hex(bytes));
        }
    }
}

pub(crate) fn pools(values: &[TaskPoolValue]) -> String {
    let mut out = String::new();
    for pool in values {
        let _ = writeln!(out, "pool {}", pool.task_pool.path);
        for (i, task) in pool.task_values.iter().enumerate() {
            match task {
                TaskValue::Uninit => {
                    let _ = writeln!(out, "  task {i}: uninit");
                }
                TaskValue::Init(f) => {
                    let _ = writeln!(out, "  task {i}:");
                    future(&mut out, f, 2);
                }
            }
        }
    }
    out
}
