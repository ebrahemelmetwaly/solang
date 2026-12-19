// SPDX-License-Identifier: Apache-2.0

use solang::codegen::Options;
use solang::file_resolver::FileResolver;
use solang::sema::ast::Namespace;
use solang::{compile, Target};
use solang_parser::diagnostics::Level;
use std::ffi::OsStr;

fn compile_soroban(src: &str) -> Namespace {
    let tmp_file = OsStr::new("test.sol");
    let mut cache = FileResolver::default();
    cache.set_file_contents(tmp_file.to_str().unwrap(), src.to_string());
    let opt = inkwell::OptimizationLevel::Default;

    let (_, ns) = compile(
        tmp_file,
        &mut cache,
        Target::Soroban,
        &Options {
            opt_level: opt.into(),
            log_runtime_errors: true,
            log_prints: true,
            #[cfg(feature = "wasm_opt")]
            wasm_opt: Some(contract_build::OptimizationPasses::Z),
            soroban_version: None,
            ..Default::default()
        },
        vec!["unknown".to_string()],
        "0.0.1",
    );

    ns
}

fn assert_try_catch_rejected(src: &str) {
    let ns = compile_soroban(src);

    let errors = ns
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.level == Level::Error)
        .collect::<Vec<_>>();

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0]
        .message
        .starts_with("The try-catch statement is not supported on Soroban"));
}

#[test]
fn try_catch_is_rejected_on_soroban() {
    // The exact sample from issue #2067.
    assert_try_catch_rejected(
        r#"contract Other {
    function f() public pure returns (uint64) { return 1; }
}

contract C {
    function g(Other o) public returns (uint64) {
        try o.f() returns (uint64 v) {
            return v;
        } catch {
            return 0;
        }
    }
}"#,
    );
}

#[test]
fn try_catch_without_returns_is_rejected_on_soroban() {
    assert_try_catch_rejected(
        r#"contract C {
    function f(address other) public {
        try I(other).g() {} catch {}
    }
}

interface I {
    function g() external;
}"#,
    );
}

#[test]
fn try_catch_with_error_clause_is_rejected_on_soroban() {
    assert_try_catch_rejected(
        r#"contract C {
    function f(address other) public returns (uint64) {
        try I(other).g() returns (uint64 v) {
            return v;
        } catch Error(string memory) {
            return 0;
        }
    }
}

interface I {
    function g() external returns (uint64);
}"#,
    );
}

#[test]
fn try_catch_with_panic_and_bytes_clauses_is_rejected_on_soroban() {
    assert_try_catch_rejected(
        r#"contract C {
    function f(address other) public returns (uint64) {
        try I(other).g() returns (uint64 v) {
            return v;
        } catch Panic(uint) {
            return 1;
        } catch (bytes memory) {
            return 2;
        }
    }
}

interface I {
    function g() external returns (uint64);
}"#,
    );
}
