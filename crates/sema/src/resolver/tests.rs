#![allow(clippy::arc_with_non_send_sync)]

use super::Options;
use super::Resolver;
use crate::builtin::BUILTIN_FUNCTION_NAMES;
use crate::pre_process::pre_process_program;
use crate::resolver::resolve_program;
use crate::resolver::resolve_program_with_opts;
use crate::resolver::scope::*;
use crate::ty::{Type, TypeKind};
use anyhow::Result;
use kcl_ast::MAIN_PKG;
use kcl_ast::ast;
use kcl_ast::pos::ContainsPos;
use kcl_error::*;
use kcl_parser::LoadProgramOptions;
use kcl_parser::ParseSession;
use kcl_parser::load_program;
use kcl_parser::parse_file_force_errors;
use kcl_utils::path::PathPrefix;
use parking_lot::lock_api::RwLock;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::RwLock as Lock;

pub fn parse_program(filename: &str) -> Result<ast::Program> {
    let abspath = std::fs::canonicalize(std::path::PathBuf::from(filename)).expect(filename);

    let mut prog = ast::Program {
        root: abspath.parent().unwrap().adjust_canonicalization(),
        pkgs: HashMap::new(),
        modules: HashMap::new(),
        pkgs_not_imported: HashMap::new(),
        modules_not_imported: HashMap::new(),
    };

    let mut module = parse_file_force_errors(abspath.to_str().unwrap(), None)?;
    module.filename = filename.to_string();

    prog.pkgs
        .insert(kcl_ast::MAIN_PKG.to_string(), vec![filename.to_string()]);

    prog.modules
        .insert(filename.to_string(), Arc::new(Lock::new(module)));

    Ok(prog)
}

#[test]
fn test_scope() {
    let mut scope = builtin_scope();
    for name in BUILTIN_FUNCTION_NAMES {
        let obj = scope.lookup(name).unwrap();
        let obj_ref = obj.borrow_mut();
        assert!(obj_ref.ty.is_func());
    }
    for name in BUILTIN_FUNCTION_NAMES {
        scope.set_ty(name, Arc::new(Type::ANY));
    }
    for name in BUILTIN_FUNCTION_NAMES {
        let obj = scope.lookup(name).unwrap();
        let obj_ref = obj.borrow_mut();
        assert!(obj_ref.ty.is_any());
    }
}

#[test]
fn test_resolve_program() {
    let mut program = parse_program("./src/resolver/test_data/assign.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.pkgpaths(), vec!["__main__".to_string()]);
    let main_scope = scope.main_scope().unwrap();
    let main_scope = main_scope.borrow_mut();
    // `a` and `b` live in the per-file scope introduced for issue #1740,
    // so reach into it via the recursive helper.
    assert!(main_scope.find_obj_recursive("a").is_some());
    assert!(main_scope.find_obj_recursive("b").is_some());
    assert!(main_scope.lookup("print").is_none());
}

#[test]
fn test_resolve_program_with_cache() {
    let mut program = parse_program("./src/resolver/test_data/assign.k").unwrap();

    let scope = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    let cached_scope = Arc::new(RwLock::new(CachedScope::new(&scope, &program)));
    let scope = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope),
    )
    .unwrap();
    assert_eq!(scope.pkgpaths(), vec!["__main__".to_string()]);
    let main_scope = scope.main_scope().unwrap();
    let main_scope = main_scope.borrow_mut();
    // `a` and `b` live in the per-file scope introduced for issue #1740,
    // so reach into it via the recursive helper.
    assert!(main_scope.find_obj_recursive("a").is_some());
    assert!(main_scope.find_obj_recursive("b").is_some());
    assert!(main_scope.lookup("print").is_none());
}

#[test]
fn test_pkg_init_in_schema_resolve() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/pkg_init_in_schema.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(
        scope.pkgpaths(),
        vec!["__main__".to_string(), "pkg".to_string()]
    );
    let module = &program.pkgs["pkg"][0];
    let module = program
        .get_module(module)
        .expect("Failed to acquire module lock")
        .unwrap_or_else(|| panic!("module {:?} not found in program", module));
    if let ast::Stmt::Schema(schema) = &module.body[1].node {
        if let ast::Stmt::SchemaAttr(attr) = &schema.body[0].node {
            let value = attr.value.as_ref().unwrap();
            if let ast::Expr::Schema(schema_expr) = &value.node {
                assert_eq!(schema_expr.name.node.get_names(), vec!["Name".to_string()]);
            } else {
                panic!("test failed, expect schema expr, got {:?}", value)
            }
        } else {
            panic!(
                "test failed, expect schema attribute, got {:?}",
                schema.body[0]
            )
        }
    } else {
        panic!(
            "test failed, expect schema statement, got {:?}",
            module.body[1]
        )
    }
}

#[test]
fn test_resolve_program_fail() {
    let work_dir = "./src/resolver/test_fail_data/";
    let cases = &[
        "attr.k",
        "cannot_find_member_0.k",
        "cannot_find_member_1.k",
        "cannot_find_module.k",
        "comp_clause_error_0.k",
        "comp_clause_error_1.k",
        "comp_clause_error_2.k",
        "comp_clause_error_3.k",
        "comp_clause_error_4.k",
        "config_expr.k",
        "invalid_mixin_0.k",
        "invalid_mixin_1.k",
        "lambda_schema_ty_0.k",
        "lambda_schema_ty_1.k",
        "lambda_schema_ty_2.k",
        "lambda_schema_ty_3.k",
        "lambda_forward_reference.k",
        "module_optional_select.k",
        "mutable_error_0.k",
        "mutable_error_1.k",
        "unique_key_error_0.k",
        "unique_key_error_1.k",
        "unmatched_index_sign_default_value.k",
        "unmatched_args.k",
        "unmatched_nest_schema_attr_0.k",
        "unmatched_nest_schema_attr_1.k",
        "unmatched_nest_schema_attr_2.k",
        "unmatched_nest_schema_attr_3.k",
        "unmatched_schema_attr_0.k",
        "unmatched_schema_attr_1.k",
        "unmatched_schema_attr_2.k",
        "unmatched_schema_attr_3.k",
        "unmatched_schema_attr_list_default.k",
    ];
    for case in cases {
        let path = Path::new(work_dir).join(case);
        let mut program = parse_program(&path.to_string_lossy()).unwrap();
        let scope = resolve_program(&mut program).unwrap();
        assert!(!scope.handler.diagnostics.is_empty(), "{}", case);
    }
}

#[test]
fn test_resolve_program_redefine() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/redefine_import/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;

    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 2);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "the name 's' is defined multiple times, 's' must be defined only once"
    );
}

#[test]
fn test_resolve_program_mismatch_type_fail() {
    let mut program = parse_program("./src/resolver/test_fail_data/config_expr.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 1);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(diag.code, Some(DiagnosticId::Error(ErrorKind::TypeError)));
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "expected int, got {str(key):int(1)}"
    );
}

#[test]
fn test_resolve_program_cycle_reference_fail() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/cycle_reference/file2.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let err_messages = [
        "There is a circular reference between modules file1, file2",
        "There is a circular reference between modules file1, file2",
        "There is a circular reference between schemas file1.SchemaBase, file1.SchemaSub",
        "There is a circular reference between schemas file1.SchemaBase, file1.SchemaSub",
        "There is a circular reference between rules file1.RuleBase, file1.RuleSub",
        "There is a circular reference between rules file1.RuleBase, file1.RuleSub",
        "There is a circular reference between schemas file1.A, file1.B, file1.C",
        "There is a circular reference between schemas file1.A, file1.B, file1.C",
        "There is a circular reference between schemas file1.A, file1.B, file1.C",
        "Module 'file1' imported but unused",
        "Module 'file2' imported but unused",
    ];
    assert_eq!(scope.handler.diagnostics.len(), err_messages.len());
    for (diag, msg) in scope.handler.diagnostics.iter().zip(err_messages.iter()) {
        assert_eq!(diag.messages[0].message, msg.to_string(),);
    }
}

#[test]
fn test_resolve_program_private_cross_pkg_fail() {
    // kcl-lang/kcl#1576: top-level declarations prefixed with `_` are
    // module-private and must not be referenced from another package.
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/cross_pkg_private/file2.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let diagnostics = &scope.handler.diagnostics;
    assert!(
        diagnostics.iter().any(|d| d.messages[0]
            .message
            .contains("cannot reference private member '_internal' from module 'file1'")),
        "expected the private-member diagnostic, got {diagnostics:?}"
    );
}

#[test]
fn test_record_used_module() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/record_used_module.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let main_scope = scope
        .scope_map
        .get(kcl_runtime::MAIN_PKG_PATH)
        .unwrap()
        .borrow_mut()
        .clone();
    for (_, obj) in main_scope.elems {
        let obj = obj.borrow_mut().clone();
        if let ScopeObjectKind::Module(m) = obj.kind {
            for (_, used) in m.import_stmts {
                if obj.name == "math" {
                    assert!(!used);
                } else {
                    assert!(used);
                }
            }
        }
    }
}

#[test]
fn test_resolve_program_illegal_attr_fail() {
    let mut program = parse_program("./src/resolver/test_fail_data/attr.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 2);
    let expect_err_msg = "A attribute must be string type, got 'Data'";
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::IllegalAttributeError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 4);
    assert_eq!(diag.messages[0].message, expect_err_msg,);
    let diag = &scope.handler.diagnostics[1];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::IllegalAttributeError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].message, expect_err_msg,);
    assert_eq!(diag.messages[0].range.0.line, 5);
}

#[test]
fn test_resolve_program_unmatched_args_fail() {
    let mut program = parse_program("./src/resolver/test_fail_data/unmatched_args.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 3);
    let expect_err_msg = "\"Foo\" takes 1 positional argument but 3 were given";
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 6);
    assert_eq!(diag.messages[0].message, expect_err_msg);

    let expect_err_msg = "\"f\" takes 1 positional argument but 2 were given";
    let diag = &scope.handler.diagnostics[1];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 7);
    assert_eq!(diag.messages[0].message, expect_err_msg);

    let expect_err_msg = "\"Foo2\" takes 2 positional arguments but 3 were given";
    let diag = &scope.handler.diagnostics[2];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 12);
    assert_eq!(diag.messages[0].message, expect_err_msg);
}

#[test]
fn test_resolve_program_module_optional_select_fail() {
    let mut program =
        parse_program("./src/resolver/test_fail_data/module_optional_select.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 2);
    let expect_err_msg =
        "For the module type, the use of '?.log' is unnecessary and it can be modified as '.log'";
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 3);
    assert_eq!(diag.messages[0].message, expect_err_msg);

    let expect_err_msg = "Module 'math' imported but unused";
    let diag = &scope.handler.diagnostics[1];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Warning(WarningKind::UnusedImportWarning))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(diag.messages[0].range.0.line, 1);
    assert_eq!(diag.messages[0].message, expect_err_msg);
}

#[test]
fn test_lint() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/lint.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let opts = Options::default();
    pre_process_program(&mut program, &opts).unwrap();
    let mut resolver = Resolver::new(&program, opts);
    resolver.resolve_import();
    resolver.check_and_lint_all_pkgs();

    let root = &program.root.clone();
    let filename = Path::new(&root.clone())
        .join("lint.k")
        .display()
        .to_string();
    let mut handler = Handler::default();
    handler.add_warning(
        WarningKind::ImportPositionWarning,
        &[Message {
            range: (
                Position {
                    filename: filename.clone(),
                    line: 11,
                    column: Some(0),
                },
                Position {
                    filename: filename.clone(),
                    line: 11,
                    column: Some(20),
                },
            ),
            style: Style::Line,
            message: "The import stmt should be placed at the top of the module".to_string(),
            note: Some("Consider moving tihs statement to the top of the file".to_string()),
            suggested_replacement: None,
        }],
    );
    handler.add_warning(
        WarningKind::ReimportWarning,
        &[Message {
            range: (
                Position {
                    filename: filename.clone(),
                    line: 2,
                    column: Some(0),
                },
                Position {
                    filename: filename.clone(),
                    line: 2,
                    column: Some(20),
                },
            ),
            style: Style::Line,
            message: "Module 'a' is reimported multiple times".to_string(),
            note: Some("Consider removing this statement".to_string()),
            suggested_replacement: None,
        }],
    );
    handler.add_warning(
        WarningKind::UnusedImportWarning,
        &[Message {
            range: (
                Position {
                    filename: filename.clone(),
                    line: 1,
                    column: Some(0),
                },
                Position {
                    filename: filename.clone(),
                    line: 1,
                    column: Some(20),
                },
            ),
            style: Style::Line,
            message: "Module 'a' imported but unused".to_string(),
            note: Some("Consider removing this statement".to_string()),
            suggested_replacement: None,
        }],
    );
    for (d1, d2) in resolver
        .linter
        .handler
        .diagnostics
        .iter()
        .zip(handler.diagnostics.iter())
    {
        assert_eq!(d1, d2);
    }
}

#[test]
fn test_resolve_schema_doc() {
    let mut program = parse_program("./src/resolver/test_data/doc.k").unwrap();
    let scope = resolve_program(&mut program).unwrap();
    let main_scope = scope
        .scope_map
        .get(kcl_runtime::MAIN_PKG_PATH)
        .unwrap()
        .borrow_mut()
        .clone();

    let schema_scope_obj = &main_scope
        .find_obj_recursive("Server")
        .unwrap()
        .borrow()
        .clone();
    let schema_summary = match &schema_scope_obj.ty.kind {
        TypeKind::Schema(schema_ty) => schema_ty.doc.clone(),
        _ => "".to_string(),
    };

    // The schema's body scope is a child of the per-file scope introduced
    // for issue #1740, not a direct child of the package scope.
    let mut schema_scope = None;
    for child in main_scope.children.iter() {
        if matches!(child.borrow().kind, ScopeKind::Schema(_)) {
            schema_scope = Some(child.clone());
            break;
        }
        for grand in child.borrow().children.iter() {
            if matches!(grand.borrow().kind, ScopeKind::Schema(_)) {
                schema_scope = Some(grand.clone());
                break;
            }
        }
        if schema_scope.is_some() {
            break;
        }
    }
    let schema_scope = schema_scope.expect("schema scope should exist");
    let attrs_scope = &schema_scope.borrow().elems;
    assert_eq!("Server is the common user interface for long-running services adopting the best practice of Kubernetes.".to_string(), schema_summary);
    assert_eq!(
        Some(
            "Use this attribute to specify which kind of long-running service you want.
Valid values: Deployment, CafeDeployment.
See also: kusion_models/core/v1/workload_metadata.k."
                .to_string()
        ),
        attrs_scope.get("workloadType").unwrap().borrow().doc
    );
    assert_eq!(
        Some(
            "A Server-level attribute.
The name of the long-running service.
See also: kusion_models/core/v1/metadata.k."
                .to_string()
        ),
        attrs_scope.get("name").unwrap().borrow().doc
    );
    assert_eq!(
        Some(
            "A Server-level attribute.
The labels of the long-running service.
See also: kusion_models/core/v1/metadata.k."
                .to_string()
        ),
        attrs_scope.get("labels").unwrap().borrow().doc
    );
}

#[test]
fn test_pkg_scope() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/pkg_scope.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();

    assert_eq!(scope.scope_map.len(), 2);
    let main_scope = scope
        .scope_map
        .get(kcl_runtime::MAIN_PKG_PATH)
        .unwrap()
        .borrow_mut()
        .clone();
    let pkg_scope = scope.scope_map.get("pkg").unwrap().borrow_mut().clone();

    let root = &program.root.clone();
    let filename = Path::new(&root.clone())
        .join("pkg_scope.k")
        .display()
        .to_string();

    let pos = Position {
        filename: filename.clone(),
        line: 2,
        column: Some(0),
    };

    assert!(main_scope.contains_pos(&pos));

    let filename = Path::new(&root.clone())
        .join("pkg")
        .join("pkg.k")
        .display()
        .to_string();

    let pos = Position {
        filename: filename.clone(),
        line: 4,
        column: Some(0),
    };

    assert!(pkg_scope.contains_pos(&pos));
}

#[test]
fn test_system_package() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/system_package.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let main_scope = scope
        .scope_map
        .get(kcl_runtime::MAIN_PKG_PATH)
        .unwrap()
        .borrow_mut()
        .clone();

    // Issue #1740 moved imports into the per-file scope that is a direct
    // child of the package scope; look them up through the recursive
    // helper so the test continues to assert behaviour rather than
    // internal scope layout.
    assert!(
        main_scope
            .find_obj_recursive("base64")
            .unwrap()
            .borrow()
            .ty
            .is_module()
    );
    assert!(
        main_scope
            .find_obj_recursive("base64_encode")
            .unwrap()
            .borrow()
            .ty
            .is_func()
    );
    assert!(
        main_scope
            .find_obj_recursive("base64_decode")
            .unwrap()
            .borrow()
            .ty
            .is_func()
    );

    // Add assertions for base32 module
    assert!(
        main_scope
            .find_obj_recursive("base32")
            .unwrap()
            .borrow()
            .ty
            .is_module()
    );
    assert!(
        main_scope
            .find_obj_recursive("base32_encode")
            .unwrap()
            .borrow()
            .ty
            .is_func()
    );
    assert!(
        main_scope
            .find_obj_recursive("base32_decode")
            .unwrap()
            .borrow()
            .ty
            .is_func()
    );
}

#[test]
fn test_resolve_program_import_suggest() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/not_found_suggest/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 2);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "name 's' is not defined, did you mean '[\"s1\"]'?"
    );
}

#[test]
fn test_resolve_assignment_in_lambda() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/assign_in_lambda.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let main_scope = scope.scope_map.get("__main__").unwrap().clone();
    // The file scope introduced for issue #1740 sits between the package
    // scope and any in-file lexical scopes; the top-level `lambda` is a
    // direct child of that file scope.
    let mut lambda_scope = None;
    for child in main_scope.borrow().children.iter() {
        if matches!(child.borrow().kind, ScopeKind::Lambda) {
            lambda_scope = Some(child.clone());
            break;
        }
        for grand in child.borrow().children.iter() {
            if matches!(grand.borrow().kind, ScopeKind::Lambda) {
                lambda_scope = Some(grand.clone());
                break;
            }
        }
        if lambda_scope.is_some() {
            break;
        }
    }
    let lambda_scope = lambda_scope.expect("lambda scope should exist");
    assert_eq!(lambda_scope.borrow().elems.len(), 2);
    let images_scope_obj = lambda_scope.borrow().elems.get("images").unwrap().clone();
    assert_eq!(images_scope_obj.borrow().ty.ty_str(), "[str]");
}

#[test]
fn test_resolve_function_with_default_values() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/function_with_default_values.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(!scope.handler.has_errors());
    let main_scope = scope.main_scope().unwrap();
    let main_scope = main_scope.borrow();
    let func = main_scope.find_obj_recursive("is_alpha").unwrap();
    assert!(func.borrow().ty.is_func());
    let func_ty = func.borrow().ty.into_func_type();
    assert_eq!(func_ty.params.len(), 3);
    assert!(!func_ty.params[0].has_default);
    assert!(func_ty.params[1].has_default);
    assert!(func_ty.params[2].has_default);
}

#[test]
fn test_assignment_type_annotation_check_in_lambda() {
    let sess = Arc::new(ParseSession::default());
    let opts = LoadProgramOptions::default();
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/annotation_check_assignment.k"],
        Some(opts),
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 0);
}

#[test]
fn test_resolve_lambda_assignment_diagnostic() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/lambda_ty_error.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 1);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(diag.code, Some(DiagnosticId::Error(ErrorKind::TypeError)));
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "expected (int, int) -> int, got (int, int) -> str"
    );
}

#[test]
fn test_ty_check_in_dict_assign_to_schema() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/attr_ty_check.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 2);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(diag.code, Some(DiagnosticId::Error(ErrorKind::TypeError)));
    assert_eq!(diag.messages.len(), 2);
    assert_eq!(diag.messages[0].message, "expected int, got str(1)");
    assert_eq!(
        diag.messages[1].message,
        "variable is defined here, its type is int, but got str(1)"
    );
}

#[test]
fn test_pkg_not_found_suggestion() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/pkg_not_found_suggestion.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 4);
    let diag = &scope.handler.diagnostics[1];
    assert_eq!(diag.code, Some(DiagnosticId::Suggestions));
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "try 'kcl mod add k9s' to download the missing package"
    );
    let diag = &scope.handler.diagnostics[2];
    assert_eq!(diag.code, Some(DiagnosticId::Suggestions));
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "browse more packages at 'https://artifacthub.io'"
    );
}

#[test]
fn undef_lambda_param() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/undef_lambda_param.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 1);

    let root = &program.root.clone();
    let filename = Path::new(&root.clone())
        .join("undef_lambda_param.k")
        .display()
        .to_string();

    let range = scope.handler.diagnostics[0].messages[0].range.clone();

    assert_eq!(
        range,
        (
            Position {
                filename: filename.clone(),
                line: 1,
                column: Some(10),
            },
            Position {
                filename: filename.clone(),
                line: 1,
                column: Some(15),
            }
        )
    );
}

#[test]
fn test_schema_params_count() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/schema_params_miss.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 1);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(diag.messages.len(), 1);
    assert_eq!(
        diag.messages[0].message,
        "expected 1 positional argument, found 0"
    );
}

#[test]
fn test_set_ty_in_lambda() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/ty_in_lambda.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    assert_eq!(
        resolve_program(&mut program)
            .unwrap()
            .main_scope()
            .unwrap()
            .borrow()
            .find_obj_recursive("result")
            .unwrap()
            .borrow()
            .ty
            .clone()
            .ty_str(),
        "{str:str}"
    );
}

#[test]
fn test_pkg_asname() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/pkg_asname/pkg_asname.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let diags = scope.handler.diagnostics;
    assert_eq!(diags.len(), 4);
    assert_eq!(diags[0].messages[0].message, "name 'pkg' is not defined");
    assert_eq!(diags[1].messages[0].message, "name 'subpkg' is not defined");
}

#[test]
fn test_builtin_file_invalid() {
    let test_cases = [
        (
            "./src/resolver/test_data/test_builtin/read.k",
            "expected 1 positional argument, found 0",
        ),
        (
            "./src/resolver/test_data/test_builtin/glob.k",
            "expected 1 positional argument, found 0",
        ),
    ];

    for (file, expected_message) in &test_cases {
        let sess = Arc::new(ParseSession::default());
        let mut program = load_program(sess.clone(), &[file], None, None)
            .unwrap()
            .program;
        let scope = resolve_program(&mut program).unwrap();
        let diags = scope.handler.diagnostics;
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].messages[0].message, *expected_message);
    }
}

#[test]
fn test_schema_index_signature_check() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/index_signature_check.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    let diags = scope.handler.diagnostics;
    assert!(diags.is_empty())
}

#[test]
fn test_clear_cache_by_module() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/cache/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;

    let scope = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    let cached_scope = Arc::new(RwLock::new(CachedScope::new(&scope, &program)));
    // first compile
    let _ = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope.clone()),
    )
    .unwrap();

    // recompile and clear cache
    let invalidate_module = std::fs::canonicalize(std::path::PathBuf::from(
        "./src/resolver/test_data/cache/main.k",
    ))
    .unwrap()
    .to_str()
    .unwrap()
    .to_string()
    .adjust_canonicalization();

    if let Some(mut cached_scope) = cached_scope.try_write() {
        let mut invalidate_pkg_modules = HashSet::new();
        invalidate_pkg_modules.insert(invalidate_module);
        cached_scope.invalidate_pkg_modules = Some(invalidate_pkg_modules);
    };

    let _ = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope.clone()),
    )
    .unwrap();
    if let Some(cached_scope) = cached_scope.try_write() {
        // main - a
        //      - b - c
        // invalidate main, invalidate_pkgs main
        let mut expect = HashSet::new();
        expect.insert(MAIN_PKG.to_string());
        assert_eq!(cached_scope.invalidate_pkgs, expect);
    };

    // recompile and clear cache
    let invalidate_module = std::fs::canonicalize(std::path::PathBuf::from(
        "./src/resolver/test_data/cache/a/a.k",
    ))
    .unwrap()
    .to_str()
    .unwrap()
    .to_string()
    .adjust_canonicalization();

    if let Some(mut cached_scope) = cached_scope.try_write() {
        let mut invalidate_pkg_modules = HashSet::new();
        invalidate_pkg_modules.insert(invalidate_module);
        cached_scope.invalidate_pkg_modules = Some(invalidate_pkg_modules);
    };

    let _ = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope.clone()),
    )
    .unwrap();

    if let Some(cached_scope) = cached_scope.try_write() {
        // main - a
        //      - b - c
        // invalidate a, invalidate_pkgs a, main
        let mut expect = HashSet::new();
        expect.insert(MAIN_PKG.to_string());
        expect.insert("cache.a".to_string());
        assert_eq!(cached_scope.invalidate_pkgs, expect);
    };

    // recompile and clear cache
    let invalidate_module = std::fs::canonicalize(std::path::PathBuf::from(
        "./src/resolver/test_data/cache/b/b.k",
    ))
    .unwrap()
    .to_str()
    .unwrap()
    .to_string()
    .adjust_canonicalization();

    if let Some(mut cached_scope) = cached_scope.try_write() {
        let mut invalidate_pkg_modules = HashSet::new();
        invalidate_pkg_modules.insert(invalidate_module);
        cached_scope.invalidate_pkg_modules = Some(invalidate_pkg_modules);
    };

    let _ = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope.clone()),
    )
    .unwrap();

    if let Some(cached_scope) = cached_scope.try_write() {
        // main - a
        //      - b - c
        // invalidate b, invalidate_pkgs b, main
        let mut expect = HashSet::new();
        expect.insert(MAIN_PKG.to_string());
        expect.insert("cache.b".to_string());
        assert_eq!(cached_scope.invalidate_pkgs, expect);
    };

    // recompile and clear cache
    let invalidate_module = std::fs::canonicalize(std::path::PathBuf::from(
        "./src/resolver/test_data/cache/c/c.k",
    ))
    .unwrap()
    .to_str()
    .unwrap()
    .to_string()
    .adjust_canonicalization();

    if let Some(mut cached_scope) = cached_scope.try_write() {
        let mut invalidate_pkg_modules = HashSet::new();
        invalidate_pkg_modules.insert(invalidate_module);
        cached_scope.invalidate_pkg_modules = Some(invalidate_pkg_modules);
    };

    let _ = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(cached_scope.clone()),
    )
    .unwrap();

    if let Some(cached_scope) = cached_scope.try_write() {
        // main - a
        //      - b - c
        // invalidate c, invalidate_pkgs c, b, main
        let mut expect = HashSet::new();
        expect.insert(MAIN_PKG.to_string());
        expect.insert("cache.b".to_string());
        expect.insert("cache.c".to_string());
        assert_eq!(cached_scope.invalidate_pkgs, expect);
    };
}

#[test]
fn clear_cache_test() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/cache/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;

    let scope_cache = Arc::new(RwLock::new(CachedScope::default()));
    let first_scope = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(scope_cache.clone()),
    )
    .unwrap();

    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_data/cache/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;

    let second_scope = resolve_program_with_opts(
        &mut program,
        Options {
            merge_program: false,
            type_erasure: false,
            ..Default::default()
        },
        Some(scope_cache.clone()),
    )
    .unwrap();
    let first_node_ty_map_len = first_scope.node_ty_map.borrow().len();
    let second_node_ty_map_len = second_scope.node_ty_map.borrow().len();
    assert_eq!(first_node_ty_map_len, second_node_ty_map_len);
    assert_eq!(first_scope.scope_map.len(), second_scope.scope_map.len());
    assert_eq!(
        first_scope.schema_mapping.len(),
        second_scope.schema_mapping.len()
    );
}

#[test]
fn test_resolve_program_valid_mixin_host_attr() {
    let path = "./src/resolver/test_data/valid_mixin_host_attr.k";
    let mut program = parse_program(path).unwrap();
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "valid mixin host-attr access produced unexpected errors: {:?}",
        scope.handler.diagnostics
    );
}

#[test]
fn test_resolve_program_invalid_mixin_error_count() {
    let path = "./src/resolver/test_fail_data/invalid_mixin_1.k";
    let mut program = parse_program(path).unwrap();
    let scope = resolve_program(&mut program).unwrap();
    let msgs: Vec<&str> = scope
        .handler
        .diagnostics
        .iter()
        .flat_map(|d| d.messages.iter().map(|m| m.message.as_str()))
        .collect();
    assert_eq!(
        msgs.len(),
        3,
        "Expected exactly 3 'UndefinedSchema is not defined' errors (one per broken_1/2/3), got: {:?}",
        msgs
    );
    assert!(
        msgs.iter().all(|m| m.contains("UndefinedSchema")),
        "All errors should reference 'UndefinedSchema', got: {:?}",
        msgs
    );
}

#[test]
fn test_resolve_program_missing_required_attr() {
    let sess = Arc::new(ParseSession::default());

    // Missing required attribute should surface a compile-time diagnostic.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_0.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert_eq!(scope.handler.diagnostics.len(), 1);
    let diag = &scope.handler.diagnostics[0];
    assert_eq!(
        diag.code,
        Some(DiagnosticId::Error(ErrorKind::CompileError))
    );
    assert_eq!(
        diag.messages[0].message,
        "attribute 'name' of Person is required and can't be None or Undefined"
    );

    // Providing the attribute should produce no errors.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_1.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );

    // `**expr` unpacking is checked conservatively at runtime, so the
    // resolver should not emit a false positive here.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_2.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );

    // Issue kcl-lang/kcl#2143, Case A: top-level unification across
    // statements. After merge_program, both `age` and `name` end up in the
    // same ConfigExpr.items list, so no diagnostic should be reported.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_top_unif_0.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );

    // Issue kcl-lang/kcl#2143, Case B: dotted-path keys. The pre-processor
    // desugars `main.name` into a sibling `main: {name = "main"}` entry; the
    // merge-aware check unions the provided attrs from siblings with the
    // same key.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_dotted_0.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );

    // Issue kcl-lang/kcl#2143, Case D: nested unification inside a parent
    // schema. After merge_program, both `age` and `name` end up in the same
    // inner ConfigExpr.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_nested_unif_0.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );

    // Issue kcl-lang/kcl#2143, Case C: index-signature default. The parent
    // schema has an index signature whose default expression is opaque to
    // the resolver, so the static check should skip the inner schema expr.
    let mut program = load_program(
        sess.clone(),
        &["./src/resolver/test_fail_data/missing_required_attr_index_sig_0.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    let scope = resolve_program(&mut program).unwrap();
    assert!(
        scope.handler.diagnostics.is_empty(),
        "{:?}",
        scope.handler.diagnostics
    );
}

/// Importing schemas must not deep-copy their check expressions on every
/// schema-type copy. v0.13.3 stored the check AST on [`SchemaType`] and
/// cloned it for each of the repeated global-type scans, the scope object,
/// `schema_mapping`, and every parent or mixin embedding. That was a fixed
/// cost per check expression even when the importer never instantiated a
/// schema (kcl-lang/kcl#2266).
#[test]
fn test_issue_2266_imported_schema_checks_are_shared() {
    let sess = Arc::new(ParseSession::default());
    let mut program = load_program(
        sess,
        &["./src/resolver/test_data/issue_2266/main.k"],
        None,
        None,
    )
    .unwrap()
    .program;
    // The repro imports the library and evaluates nothing from it, so the
    // only diagnostic is the unused-import warning. Schema checks must still
    // type-check.
    let scope = resolve_program_with_opts(
        &mut program,
        Options {
            lint_check: false,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    let errors: Vec<_> = scope
        .handler
        .diagnostics
        .iter()
        .filter(|diag| diag.level == Level::Error)
        .collect();
    assert!(
        errors.is_empty(),
        "importing the library must not fail type checking: {errors:?}"
    );

    let base = schema_in_scope(&scope, "lib", "Base");
    let child = schema_in_scope(&scope, "lib", "Child");
    let mixin = schema_in_scope(&scope, "lib", "ExtraMixin");
    let plain = schema_in_scope(&scope, "lib", "S0");
    let same_len = schema_in_scope(&scope, "lib", "S1");
    let rule = schema_in_scope(&scope, "lib", "NameRule");

    assert!(!base.is_instance, "imported Base must stay a definition");
    assert!(mixin.is_mixin);
    assert!(rule.is_rule);
    assert_eq!(
        check_messages(&base),
        vec!["name too short", "name still short"]
    );
    assert_eq!(check_messages(&child), vec!["age must be positive"]);
    assert_eq!(check_messages(&mixin), vec!["extra too short"]);
    assert_eq!(
        check_messages(&plain),
        vec![
            "a0 too short (0)",
            "a0 too short (1)",
            "a0 too short (2)",
            "a0 too short (3)",
            "a0 too short (4)",
            "a0 too short (5)",
        ]
    );
    assert_eq!(
        check_messages(&same_len),
        vec!["a1 too short (0)", "a1 too short (1)"]
    );
    assert_eq!(check_messages(&rule), vec!["kept for validation"]);

    // Two schemas with the same number of checks must not share one list.
    assert!(
        !Arc::ptr_eq(&base.checks, &same_len.checks),
        "Base and S1 must keep distinct check expressions"
    );

    for name in ["Base", "Child", "ExtraMixin", "S0", "S1"] {
        let in_scope = schema_in_scope(&scope, "lib", name);
        let mapped = schema_in_mapping(&scope, "lib", name);
        assert!(
            Arc::ptr_eq(&in_scope.checks, &mapped.checks),
            "{name}: scope type and schema_mapping each own a copy of the check expressions"
        );
        let cloned = in_scope.clone();
        assert!(
            Arc::ptr_eq(&in_scope.checks, &cloned.checks),
            "{name}: SchemaType::clone deep-copied the check expressions"
        );
    }

    let base_in_child = child.base.as_ref().expect("Child extends Base");
    assert!(
        Arc::ptr_eq(&base.checks, &base_in_child.checks),
        "embedding Base in Child deep-copied Base's check expressions"
    );
    assert!(
        !Arc::ptr_eq(&child.checks, &base.checks),
        "Child must keep its own check expressions"
    );
    assert_eq!(child.mixins.len(), 1);
    assert!(
        Arc::ptr_eq(&mixin.checks, &child.mixins[0].checks),
        "embedding ExtraMixin in Child deep-copied the mixin check expressions"
    );

    let cloned_rule = rule.clone();
    assert!(
        Arc::ptr_eq(&rule.checks, &cloned_rule.checks),
        "cloning a rule type deep-copied its check expressions"
    );
}

fn schema_in_scope(scope: &ProgramScope, pkg: &str, name: &str) -> crate::ty::SchemaType {
    let pkg_scope = scope
        .scope_map
        .get(pkg)
        .unwrap_or_else(|| {
            panic!(
                "package {pkg} is not in scope, have {:?}",
                scope.scope_map.keys().collect::<Vec<_>>()
            )
        })
        .borrow();
    let obj = pkg_scope
        .elems
        .get(name)
        .unwrap_or_else(|| panic!("name {name} is not in package {pkg}"))
        .borrow();
    assert!(
        obj.ty.is_schema(),
        "{pkg}.{name} resolved to {}",
        obj.ty.ty_str()
    );
    obj.ty.into_schema_type()
}

fn schema_in_mapping(scope: &ProgramScope, pkg: &str, name: &str) -> crate::ty::SchemaType {
    let key = kcl_runtime::schema_runtime_type(name, pkg);
    scope
        .schema_mapping
        .get(&key)
        .unwrap_or_else(|| panic!("schema {key} is not in schema_mapping"))
        .borrow()
        .clone()
}

fn check_messages(schema: &crate::ty::SchemaType) -> Vec<&str> {
    schema
        .checks
        .iter()
        .map(|check| match check.msg.as_ref().map(|msg| &msg.node) {
            Some(ast::Expr::StringLit(lit)) => lit.value.as_str(),
            other => panic!("check message is not a string literal: {other:?}"),
        })
        .collect()
}
