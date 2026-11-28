// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn test_case_from_header(header: &str) -> Result<Option<TestCase>, String> {
    let code_block = mu::md::CodeBlock {
        header: header.parse().expect("A code block header"),
        code: "__mu::geo2d::Circle(radius = 1mm);".into(),
        line_offset: 0,
        path: None,
    };
    TestCase::from_code_block(std::path::Path::new("intro/basics.md"), &code_block)
}

const CIRCLE: &str = "__mu::geo2d::Circle(radius = 1mm);";

fn test_case(header: &str, code: &str) -> TestCase {
    let code_block = mu::md::CodeBlock {
        header: header.parse().expect("A code block header"),
        code: code.into(),
        line_offset: 0,
        path: None,
    };
    TestCase::from_code_block(std::path::Path::new("intro/basics.md"), &code_block)
        .expect("Valid")
        .expect("A test")
}

/// A configuration without standard library.
fn no_std() -> mu::DriverConfig {
    mu::DriverConfig {
        no_std: true,
        ..Default::default()
    }
}

/// A compiler without standard library.
fn compiler() -> mu::Compiler {
    mu::Compiler::from_config(&no_std())
}

/// Run a test of `code` with a compiler without standard library.
fn run(header: &str, code: &str) -> TestResult {
    test_case(header, code)
        .run(&mut compiler())
        .expect("No panic")
}

#[test]
fn from_code_block_defaults() {
    let test_case = test_case_from_header("mu,circle")
        .expect("Valid")
        .expect("A test");
    assert_eq!(test_case.name, "intro::basics::circle");
    assert!(matches!(
        test_case.mode,
        TestMode::Export { path: None, .. }
    ));
    assert!(matches!(test_case.result, ExpectedTestResult::Ok));
}

#[test]
fn from_code_block_parameters() {
    let test_case = test_case_from_header("mu,circle?mode=parse&result=fail")
        .expect("Valid")
        .expect("A test");
    assert!(matches!(test_case.mode, TestMode::Parse));
    assert!(matches!(test_case.result, ExpectedTestResult::Fail));

    let test_case = test_case_from_header("mu,circle?mode=export&path=circle.svg&resolution=0.5mm")
        .expect("Valid")
        .expect("A test");
    let TestMode::Export { resolution, path } = test_case.mode else {
        panic!("An export test");
    };
    assert!((resolution.linear - 0.5).abs() < 1e-6);
    assert_eq!(path, Some("circle.svg".into()));

    let test_case = test_case_from_header("mu,circle?emit=model,ir,ast")
        .expect("Valid")
        .expect("A test");
    assert_eq!(test_case.emit, [Emit::Model, Emit::Ir, Emit::Ast]);

    for (header, mode) in [("mu,a?mode=todo", "todo"), ("mu,a?mode=compile", "compile")] {
        let test_case = test_case_from_header(header)
            .expect("Valid")
            .expect("A test");
        assert!(
            matches!(
                (&test_case.mode, mode),
                (TestMode::Todo, "todo") | (TestMode::Compile, "compile")
            ),
            "{header}"
        );
    }
}

#[test]
fn from_code_block_no_test() {
    // Unnamed code blocks and other languages are no tests.
    assert!(test_case_from_header("mu").expect("Valid").is_none());
    assert!(
        test_case_from_header("rust,circle")
            .expect("Valid")
            .is_none()
    );
}

#[test]
fn from_code_block_invalid() {
    for header in [
        "mu,circle?mode=foo",
        "mu,circle?result=maybe",
        "mu,circle?resolution=fine",
        "mu,circle?emit=model,lib",
    ] {
        let err = test_case_from_header(header).expect_err(header);
        assert!(err.contains("intro::basics::circle"), "{err}");
    }
}

#[test]
fn run_modes() {
    assert_eq!(
        run("mu,a?mode=todo", "this is no µcad").status,
        TestStatus::Todo
    );
    assert_eq!(run("mu,a?mode=parse", CIRCLE).status, TestStatus::Ok);

    let result = run("mu,a", CIRCLE);
    assert_eq!(result.status, TestStatus::Ok, "{}", result.log_output);
    assert!(!result.log_output.contains("-- Model --"));

    let dir = tempfile::tempdir().expect("temp dir");
    let svg = dir.path().join("circle.svg");
    let result = run(&format!("mu,a?mode=export&path={}", svg.display()), CIRCLE);
    assert_eq!(result.status, TestStatus::Ok, "{}", result.log_output);
    assert!(svg.is_file());
}

/// An export test of code without geometry is only compiled and passes.
#[test]
fn run_export_without_geometry() {
    let result = run("mu,a", "a = 2cm;\nb = a * 2;");
    assert_eq!(result.status, TestStatus::Ok, "{}", result.log_output);
    assert!(result.log_output.contains("No model to export."));
}

/// An export test of a sketch without primitives is only compiled and passes.
#[test]
fn run_export_empty_sketch() {
    let result = run(
        "mu,a",
        "sketch S() {\n    __mu::debug::assert(cond = true);\n}\nS();",
    );
    assert_eq!(result.status, TestStatus::Ok, "{}", result.log_output);
    assert!(result.log_output.contains("No model to export."));
}

#[test]
fn run_expected_result() {
    let parse_error = "__mu::geo2d::Circle(radius = 1mm;";
    assert_eq!(run("mu,a?mode=parse", parse_error).status, TestStatus::Fail);
    assert_eq!(
        run("mu,a?mode=parse&result=fail", parse_error).status,
        TestStatus::FailOk
    );
    assert_eq!(
        run("mu,a?mode=compile&result=fail", "Unknown();").status,
        TestStatus::FailOk
    );
    assert_eq!(
        run("mu,a?mode=compile&result=fail", CIRCLE).status,
        TestStatus::OkFail
    );
}

#[test]
fn run_suite() {
    let suite = |test_cases| TestSuite {
        name: None,
        test_cases,
    };

    let results = suite(vec![
        test_case("mu,a?mode=compile", CIRCLE),
        test_case("mu,b?mode=compile&result=fail", "Unknown();"),
        test_case("mu,c?mode=todo", ""),
    ])
    .run(true, &mut compiler());
    assert!(results.is_success());
    assert_eq!(results.summary(), "1 ok, 1 fail_ok, 1 todo");

    let results = suite(vec![
        test_case("mu,a?mode=compile", CIRCLE),
        test_case("mu,b?mode=compile", "Unknown();"),
    ])
    .run(true, &mut compiler());
    assert!(!results.is_success());
    assert_eq!(results.summary(), "1 ok, 1 fail");
}

#[test]
fn panic_message() {
    let panic = |f: fn()| Panic::from(std::panic::catch_unwind(f).expect_err("A panic"));
    assert_eq!(panic(|| panic!("static")).to_string(), "Panic: static");
    assert_eq!(
        panic(|| panic!("formatted {}", 42)).to_string(),
        "Panic: formatted 42"
    );
}

#[test]
fn results_to_md() {
    let results = TestSuite {
        name: Some("Book".into()),
        test_cases: vec![
            test_case("mu,a?mode=compile", CIRCLE),
            test_case("mu,b?mode=compile", "Unknown();"),
        ],
    }
    .run(true, &mut compiler());
    let md = results.to_md().to_string();

    assert!(md.starts_with("# Book"), "{md}");
    assert!(md.contains("**2** tests have been run"), "{md}");
    assert!(md.contains("1 ok, 1 fail"), "{md}");
    assert!(md.contains("| intro::basics::a |"), "{md}");
    assert!(md.contains("## Failures"), "{md}");
    assert!(md.contains("### intro::basics::b"), "{md}");
    assert!(md.contains("Unresolved symbol: Unknown"), "{md}");
    // Logs are written without colors.
    assert!(!md.contains('\u{1b}'), "{md}");
}

#[test]
fn write_result_files() {
    let dir = tempfile::tempdir().expect("temp dir");
    let md_file = dir.path().join("test.md");
    let code_block = mu::md::CodeBlock {
        header: "mu,circle?mode=compile"
            .parse()
            .expect("A code block header"),
        code: CIRCLE.into(),
        line_offset: 4,
        path: Some(md_file.clone()),
    };
    let test_case = TestCase::from_code_block(std::path::Path::new("test.md"), &code_block)
        .expect("Valid")
        .expect("A test");

    TestSuite {
        name: None,
        test_cases: vec![test_case],
    }
    .run(false, &mut compiler());

    // Only the log is written, no image.
    assert!(!dir.path().join(".test/circle.svg").exists());

    let log = std::fs::read_to_string(dir.path().join(".test/circle.log")).expect("A log");
    assert!(log.contains("Test name: test::circle"), "{log}");
    assert!(log.contains("Expected result: ok"), "{log}");
    assert!(log.contains("test.md:5"), "{log}");
    assert!(log.contains(&format!("    5:   {CIRCLE}")), "{log}");
    assert!(!log.contains("-- Model --"), "{log}");
    assert!(log.ends_with("-- Test Result --\nOK\n"), "{log}");
}

/// Run the test `header` of a markdown file in a temporary directory, returns the directory.
fn run_in_dir(header: &str, code: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    let code_block = mu::md::CodeBlock {
        header: header.parse().expect("A code block header"),
        code: code.into(),
        line_offset: 0,
        path: Some(dir.path().join("test.md")),
    };
    let test_case = TestCase::from_code_block(std::path::Path::new("test.md"), &code_block)
        .expect("Valid")
        .expect("A test");
    TestSuite {
        name: None,
        test_cases: vec![test_case],
    }
    .run(false, &mut compiler());
    dir
}

/// Emitted artifacts are written into the test directory, the log contains their file names.
#[test]
fn emit_artifacts() {
    let dir = run_in_dir("mu,circle?mode=compile&emit=model,ir,ast", CIRCLE);
    let log = std::fs::read_to_string(dir.path().join(".test/circle.log")).expect("A log");

    use mu::ArtifactKind::*;
    for kind in [Ast, Ir, ModelTree] {
        let ext = kind.ext();
        assert!(
            dir.path().join(format!(".test/circle.{ext}")).is_file(),
            "{ext}"
        );
        assert!(log.contains(&format!("Emitted 'circle.{ext}'.")), "{log}");
    }
    assert!(log.ends_with("-- Test Result --\nOK\n"), "{log}");
}

/// Artifacts are only written if they are enabled.
#[test]
fn emit_nothing() {
    let dir = run_in_dir("mu,circle?mode=compile", CIRCLE);
    for ext in ["model", "ir", "ast"] {
        assert!(
            !dir.path().join(format!(".test/circle.{ext}")).exists(),
            "{ext}"
        );
    }
}

/// A parse test emits only the AST.
#[test]
fn emit_when_parsing() {
    let dir = run_in_dir("mu,circle?mode=parse&emit=ast,ir", CIRCLE);
    let log = std::fs::read_to_string(dir.path().join(".test/circle.log")).expect("A log");
    assert!(dir.path().join(".test/circle.muast").is_file());
    assert!(log.contains("Emitted 'circle.muast'."), "{log}");
    assert!(
        log.contains("Only the AST is emitted when parsing"),
        "{log}"
    );
}

/// The examples of the language reference are tests of the language, which `cargo test` runs.
#[test]
fn language_reference() {
    run_mdbook_test("docs/reference", true, None);
}

/// Return the tutorials as tests.
#[test]
fn tutorials() {
    run_mdbook_test("docs/tutorials", true, None);
}

/// The examples are tests in the generated book `µcad by example`.
#[test]
fn examples() {
    use mu::docgen::GenerateDoc;
    let root = crate::change_version::workspace_root();
    let book = root.join("target/doctest/examples-book");
    let _ = std::fs::remove_dir_all(&book);
    mu::docgen::ExamplesDocGenerator::new(root.join("examples"))
        .write_doc(&book)
        .expect("The book of the examples");
    run_mdbook_test(&book, true, None);
}

/// The examples in the doc comments of the standard library are tests in its generated book.
#[test]
fn standard_library() {
    use mu::docgen::GenerateDoc;
    let root = crate::change_version::workspace_root();
    let book = root.join("target/doctest/std-book");
    let _ = std::fs::remove_dir_all(&book);
    let std = mu::stdlib::load(root.join("crates/std/lib/std"));
    mu::docgen::LibraryDocGenerator::new(&std)
        .write_doc(&book)
        .expect("The book of the standard library");
    run_mdbook_test(&book, true, None);
}

/// The examples of the builtin library are tests in the pages of its modules, which are in the
/// language reference.
#[test]
fn builtin_library() {
    let root = crate::change_version::workspace_root();
    let book = root.join("target/doctest/builtin-book");
    let _ = std::fs::remove_dir_all(&book);
    let mut mdbook = mu::md::MdBook::new(mu::md::MdBookConfig::default());
    for module in mu::BuiltinLibrary::new().modules() {
        let name = module.info.name;
        let page = mu::docgen::language::builtin::module(name).expect("A module");
        mdbook.add_md(format!("{}.md", module.info.item_name()), page);
    }
    mdbook.save(&book).expect("The book of the builtin library");
    run_mdbook_test(&book, true, None);
}
