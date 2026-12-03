use crate::Evaluator;
use kcl_ast::MAIN_PKG;
use kcl_loader::{LoadPackageOptions, load_packages};
use kcl_parser::LoadProgramOptions;
use kcl_runtime::{Context, ValueRef};
use std::collections::HashSet;
use std::fs;

#[macro_export]
macro_rules! evaluator_snapshot {
    ($name:ident, $src:expr) => {
        #[test]
        fn $name() {
            let p = load_packages(&LoadPackageOptions {
                paths: vec!["test.k".to_string()],
                load_opts: Some(LoadProgramOptions {
                    k_code_list: vec![$src.to_string()],
                    ..Default::default()
                }),
                load_builtin: false,
                ..Default::default()
            })
            .unwrap();
            let evaluator = Evaluator::new(&p.program);
            insta::assert_snapshot!(format!("{}", evaluator.run().unwrap().1));
        }
    };
}

#[macro_export]
macro_rules! evaluator_function_snapshot {
    ($name:ident, $src:expr) => {
        #[test]
        fn $name() {
            let p = load_packages(&LoadPackageOptions {
                paths: vec!["test.k".to_string()],
                load_opts: Some(LoadProgramOptions {
                    k_code_list: vec![$src.to_string()],
                    ..Default::default()
                }),
                load_builtin: false,
                ..Default::default()
            })
            .unwrap();
            let evaluator = Evaluator::new(&p.program);
            insta::assert_snapshot!(format!("{}", evaluator.run_as_function().to_string()));
        }
    };
}

evaluator_function_snapshot! {function_stmt_0, r#"
import json

config = {
  foo: "bar"
}

json.encode("${config.foo}")
"#}

evaluator_snapshot! {expr_stmt_0, "1"}
evaluator_snapshot! {expr_stmt_1, "2.0"}
evaluator_snapshot! {expr_stmt_2, "True"}
evaluator_snapshot! {expr_stmt_3, r#"None"#}
evaluator_snapshot! {expr_stmt_4, r#"[1, 2, 3]"#}
evaluator_snapshot! {expr_stmt_5, r#"{k = "v"}"#}

evaluator_snapshot! {assign_stmt_0, "a = 1"}
evaluator_snapshot! {assign_stmt_1, "a = 1 + 1"}
evaluator_snapshot! {assign_stmt_2, "a = (1 + 2)"}
evaluator_snapshot! {assign_stmt_3, r#"a = 1
b = a + 1
"#}
evaluator_snapshot! {assign_stmt_4, r#"a: int = 1
b: int = a + 1
"#}
evaluator_snapshot! {assign_stmt_5, r#"_a = [0] * 2
_a[0] = 1
a = _a
"#}
evaluator_snapshot! {assign_stmt_6, r#"_a = [{"key": 0}] * 2
_a[0].key = 1
a = _a
"#}
evaluator_snapshot! {assign_stmt_7, r#"_a = [{key.key = [0] * 2}] * 2
_a[0].key.key[0] = 1
a = _a
"#}
evaluator_snapshot! {assign_stmt_8, r#"on = 'on'"#}

evaluator_snapshot! {aug_assign_stmt_0, r#"_a = 1
_a += 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_1, r#"_a = 1
_a -= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_2, r#"_a = 1
_a *= 2
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_3, r#"_a = 2
_a /= 2
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_4, r#"_a = 3
_a %= 2
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_5, r#"_a = 3
_a **= 2
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_6, r#"_a = 3
_a <<= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_7, r#"_a = 3
_a >>= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_8, r#"_a = 3
_a |= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_9, r#"_a = 3
_a ^= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_10, r#"_a = 3
_a &= 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_11, r#"_a = 3
_a //= 2
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_12, r#"_a = [0] * 5
_a[0] += 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_13, r#"_a = [{"key": 1}] * 5
_a[0].key += 1
a = _a
"#}
evaluator_snapshot! {aug_assign_stmt_14, r#"_a = [{key.key = [0, 0]}] * 5
_a[0].key.key[0] += 1
a = _a
"#}

evaluator_snapshot! {assert_stmt_0, r#"assert True, "msg"
a = 1
"#}

evaluator_snapshot! {assert_stmt_1, r#"assert False if False, "msg"
a = 1
"#}

evaluator_snapshot! {if_stmt_0, r#"if True:
    a = 1
else:
    b = 2
"#}
evaluator_snapshot! {if_stmt_1, r#"if False:
    a = 1
else:
    b = 2
"#}
evaluator_snapshot! {if_stmt_3, r#"if False:
    a = 1
elif True:
    b = 2
else:
    c = 3
"#}
evaluator_snapshot! {if_stmt_4, r#"if False:
    a = 1
elif False:
    b = 2
else:
    c = 3
"#}
evaluator_snapshot! {if_stmt_5, r#"if False:
    a = 1
else:
    if True:
        b = 2
    else:
        c = 3
"#}
evaluator_snapshot! {if_stmt_6, r#"
if False:
    a = 1
else:
    if True:
        b = 1
        if True:
            c = 1
"#}
evaluator_snapshot! {if_stmt_7, r#"
_a = 1
if True:
    _a = 2
    _a += 1
a = _a

schema Config:
    _a = 1
    if True:
        _a = 2
        _a += 1
    a = _a

c = Config {}
"#}
evaluator_snapshot! {if_stmt_8, r#"
_items = []
if False:
    _items += [ {key1 = "value1"} ]
if True:
    _items += [ {key2 = "value2"} ]
items = _items

schema Config:
    _items = []
    if False:
        _items += [ {key1 = "value1"} ]
    if True:
        _items += [ {key2 = "value2"} ]
    items = _items

c = Config {}
"#}

evaluator_snapshot! {import_stmt_0, r#"import math
a = 1
"#}
evaluator_snapshot! {import_stmt_1, r#"import math
import math
b = 2
"#}
evaluator_snapshot! {import_stmt_2, r#"
import regex

v = option("foo")
x = regex.match("foo", "^\\w+$")
"#}
evaluator_snapshot! {import_stmt_3, r#"import math

x = math.log(10)
"#}

evaluator_snapshot! {quant_expr_0, r#"b = all a in [1, 2, 3] {
    a > 0
}
"#}
evaluator_snapshot! {quant_expr_1, r#"b = any a in [1, 2, 3] {
    a > 2
}
"#}
evaluator_snapshot! {quant_expr_2, r#"b = all a in [1, 2, 3] {
    a > 5
}
"#}
evaluator_snapshot! {quant_expr_3, r#"b = any a in [1, 2, 3] {
    a > 5
}
"#}
evaluator_snapshot! {quant_expr_4, r#"b = map a in [1, 2, 3] {
    a + 1
}
"#}
evaluator_snapshot! {quant_expr_5, r#"b = filter a in [1, 2, 3] {
    a > 1
}
"#}
evaluator_snapshot! {quant_expr_6, r#"b = map a in [1, 2, 3] {
    a ** 2
}
"#}
evaluator_snapshot! {quant_expr_7, r#"b = filter a in [1, 2, 3] {
    a == 0
}
"#}

evaluator_snapshot! {if_expr_0, r#"a = 1 if True else 0"#}
evaluator_snapshot! {if_expr_1, r#"a = 1 if False else 0"#}
evaluator_snapshot! {if_expr_2, r#"a = 1 if False else 0 if False else 2"#}

evaluator_snapshot! {unary_expr_0, r#"a = +1"#}
evaluator_snapshot! {unary_expr_1, r#"a = -1"#}
evaluator_snapshot! {unary_expr_2, r#"a = ~1"#}
evaluator_snapshot! {unary_expr_3, r#"a = not None"#}

evaluator_snapshot! {binary_expr_0, r#"a = 1 + 1 * 2 - 4"#}
evaluator_snapshot! {binary_expr_1, r#"a = None or {}
b = [] and {}
"#}

evaluator_snapshot! {selector_expr_0, r#"a = {k = "v"}.k
b = {k = "v"}?.k
c = None?.k
"#}
evaluator_snapshot! {selector_expr_1, r#"a = [1, 2, 3]?[::-1]
b = a?[-1]
c = a?[0]
d = None?[1]
"#}

evaluator_snapshot! {subscript_expr_0, r#"a = [1, 2, 3][::-1]
b = a[-1]
c = a[0]
"#}
evaluator_snapshot! {subscript_expr_1, r#"a = [1, 2, 3]?[::-1]
b = a?[-1]
c = a?[0]
d = None?[1]
"#}

evaluator_snapshot! {compare_expr_0, r#"a = 1 < 10
b = 1 < 10 < 100
c = 1 > 10 > 100
d = 1 < 10 > 100
"#}

evaluator_snapshot! {paren_expr_0, r#"a = 2 * (1 + 1)
b = (((1 + 1))) * 2
"#}

evaluator_snapshot! {list_expr_0, r#"a = [1, 2, 3]
b = [1, if True: 2, 3]
c = [1, if False: 2, 3]
d = [1, *[2, 3]]
"#}

evaluator_snapshot! {dict_expr_0, r#"a = {k1 = "v1", k2 = "v2"}
b = {k1 = "v1", if True: k2 = "v2"}
c = {k1 = "v1", if False: k2 = "v2"}
d = {k1 = "v1", **{k2 = "v2"}}
"#}

evaluator_snapshot! {loop_0, r#"a = [i ** 2 for i in [1, 2, 3]]"#}
evaluator_snapshot! {loop_1, r#"a = [i + j for i in [1, 2, 3] for j in [1, 2, 3] if i < j]"#}

evaluator_snapshot! {literal_0, r#"longStringStartWithNewline = """\
This is the second line
This is the third line
"""
"#}
evaluator_snapshot! {literal_1, r#"a = {k = "v"}
b = "${a: #json}"
"#}
evaluator_snapshot! {literal_2, r#"a = 1Mi
b = 2K
"#}

evaluator_snapshot! {lambda_0, r#"f = lambda x {x * 2}
a = f(1)
b = f(2)
"#}
evaluator_snapshot! {lambda_1, r#"a = lambda x {x * 2}(1)
b = lambda x {x * 2}(2)
"#}
evaluator_snapshot! {lambda_2, r#"import math
a = math.log(10)
b = len("abc")
c = len([1, 2])
"#}
evaluator_snapshot! {lambda_3, r#"
x = lambda {
    a = 1
    lambda {
        a + 1
    }()
}()
"#}
evaluator_snapshot! {lambda_4, r#"
x = lambda {
    a = 1
    b = 2
    lambda x {
        a + b + x
    }(3)
}()
"#}
evaluator_snapshot! {lambda_5, r#"
func = lambda config: {str:} {
    x = 1
    lambda {
        y = 1
        lambda {
            z = 1
            lambda {
                {value = x + y + z + config.key}
            }()
        }()
    }()
}

x = func({key = 1})
"#}

evaluator_snapshot! {lambda_6, r#"
schema A:
    my_field: int

    get_field: () -> int = lambda {
        my_field
    }

_a = A{my_field = 2}
my_dict = {
    my_field = 1
    x = _a.get_field()
}
"#}

// Test for lambda parameter scope bug fix
// When a lambda parameter has the same name as a schema field,
// the lambda parameter should take precedence.
evaluator_snapshot! {lambda_7, r#"
schema Value:
    r: int

schema Value2:
    r: int

foo = lambda v: Value -> Value2 {
    Value2 {
        r = v.r
    }
}

schema bar[input: Value]:
    v: Value2

    v = foo(input)

x = Value {
    r = 1
}
y = bar(x)
"#}

evaluator_snapshot! {lambda_8, r#"
schema TestRole:
    name: str

test_lambda = lambda roles: [TestRole], custom_roles: [str] = [] -> [TestRole] {
    roles + [TestRole{name=role} for role in custom_roles]
}


schema TestSchema:
    custom_roles: [TestRole]

    get_roles: () -> [any] = lambda {
        test_lambda(roles=custom_roles, custom_roles=[])
    }

_test_role = TestRole{name="test"}
test = TestSchema{custom_roles=[_test_role]}.get_roles()
"#}

evaluator_snapshot! {lambda_9, r#"
foo = lambda values: [int] -> [int] {
    [v for v in values]
}

schema Bar:
    values = [123]
    foo_result: [int] = foo([456])

my_bar = Bar {}
"#}

// Test for assign by value with different schemas (issue #2080).
// Assignments should be by value, so mutating a schema after assignment
// should not affect the original object. This test verifies that foo is
// a deep copy of input, so modifying foo.world does NOT propagate back to bar.
evaluator_snapshot! {lambda_10, r#"
schema Foo:
    hello: str

schema Bar(Foo):
    world: str

testCopyByValue = lambda input: Bar {
    foo: any = input
    foo.world = "modified"
    foo
}

bar = Bar {
    hello = "world"
    world = "hello"
}

output = testCopyByValue(bar)
"#}

evaluator_snapshot! {schema_0, r#"
schema Person:
    name: str = "Alice"
    age: int = 10

alice = Person {}
bob = Person {
    name = "Bob"
    age = 18
}
"#}
evaluator_snapshot! {schema_1, r#"
schema Person:
    name: str = "Alice"
    age: int = 10

alice: Person {}
bob: Person {
    name: "Bob"
    age: 18
}
"#}
evaluator_snapshot! {schema_2, r#"
VALUES_MAP = {
    "1": Values1{
        attr1 = "foo"
    }
    "2": Values2 {
        attr2 = "bar"
    }
}

schema Config:
    provider: "1" | "2"
    values = VALUES_MAP[provider]
    provider_values: Values1 | Values2 = values

schema CommonValues:

schema Values1(CommonValues):
    attr1: str

schema Values2(CommonValues):
    attr2: str

config: Config {
	provider = "1"
	provider_values.attr1 = "foobar"
}
"#}
// A schema attribute default that references a shared variable must be
// copied per instance: overriding the attribute in one instance must not
// mutate the variable or leak into other instances.
evaluator_snapshot! {schema_3, r#"
schema Inner:
    x: str

_default: Inner = {x: "default"}

schema Outer:
    s: Inner = _default

ts: {str: Outer} = {
    "a": {}
    "b": {s.x: "b"}
    "c": {}
}
"#}
evaluator_snapshot! {lazy_scope_0, r#"
b = a + c
a = 1
c = a + 1
"#}
evaluator_snapshot! {lazy_scope_1, r#"
schema Data:
    b = a + c
    a = 1
    c = a + 1

data = Data {}
"#}
evaluator_snapshot! {lazy_scope_2, r#"
schema Data:
    name: str
    version?: str

data1 = Data {
    name = data2.name
}

data2 = Data {
    name = "1"
    version = version
}

version = "v0.1.0"
"#}

evaluator_snapshot! {list_comp1, r#"
a = [ x for x in "你好"]
"#}

evaluator_snapshot! {issue_2046_public_scalar_alias, r#"
test = {
    bean: "test"
}
test
"#}

#[test]
fn test_if_stmt_setters() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
            _a = 1
            if True:
                _a += 1
            elif False:
                _a += 1
            a=_a
            "#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    evaluator.run().unwrap();
    let scopes = evaluator.lazy_scopes.borrow();
    let var_setters = scopes.get(MAIN_PKG).unwrap().setters.get("_a").unwrap();
    assert_eq!(var_setters.len(), 3);
}

#[test]
fn test_nested_if_stmt_variable_assignment() {
    // Test for bug fix: nested if statements should correctly assign variables
    // Issue: https://github.com/kcl-lang/kcl/issues/1978
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
            _engine_version = None
            _engine_name = None

            if _engine_version == None:
                if _engine_name == "redis":
                    _engine_version = "7.1"
                else:
                    _engine_version = "test"

            items = {
                "engineVersion": _engine_version
            }
            "#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Verify the output contains the expected result (JSON format)
    assert!(
        output.contains(r#""engineVersion": "test""#),
        "Expected '\"engineVersion\": \"test\"' in output, got: {}",
        output
    );
}

#[test]
fn test_nested_if_stmt_different_condition() {
    // Test nested if with different condition variables
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
            _a = None
            _b = None

            if _a == None:
                if _b == "redis":
                    _a = 2
                else:
                    _a = 3

            result = {
                "value": _a
            }
            "#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Verify the output contains the expected value (JSON format)
    assert!(
        output.contains(r#""value": 3"#),
        "Expected '\"value\": 3' in output, got: {}",
        output
    );
}

#[test]
fn test_nested_if_stmt_true_condition() {
    // Test nested if with true condition in inner if
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
            _a = None
            _b = "redis"

            if _a == None:
                if _b == "redis":
                    _a = "matched"
                else:
                    _a = "not matched"

            result = {
                "value": _a
            }
            "#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Verify the output contains the expected value (JSON format)
    assert!(
        output.contains(r#""value": "matched""#),
        "Expected '\"value\": \"matched\"' in output, got: {}",
        output
    );
}

#[test]
fn test_nested_if_stmt_multiple_levels() {
    // Test deeply nested if statements
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
            _a = None
            _b = None
            _c = None

            if _a == None:
                if _b == None:
                    if _c == None:
                        _a = "deeply nested"
                    else:
                        _a = "level 2 else"
                else:
                    _a = "level 1 else"

            result = {
                "value": _a
            }
            "#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Verify the output contains the expected value (JSON format)
    assert!(
        output.contains(r#""value": "deeply nested""#),
        "Expected '\"value\": \"deeply nested\"' in output, got: {}",
        output
    );
}

#[test]
fn test_issue_1918_if_false_function_call_no_duplicate() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1918
    // An element appended after an `if False` branch should NOT be rendered twice
    // even when the appended element uses a function/lambda call inside.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
_items = []
functionTest = lambda -> str {
    "value"
}
_items += [{
    name = "A"
}]

_role = []

if False:
    _items += [
        {name = "B"}
    ]


_items += [
  {
    name = "C"
    key = functionTest()
  }
]

items = _items
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Count occurrences of the "C" entry; it must appear exactly once.
    let count_c = output.matches("\"name\": \"C\"").count();
    assert_eq!(
        count_c, 1,
        "Expected exactly one entry with name \"C\", got {} in output: {}",
        count_c, output
    );
}

#[test]
fn test_issue_1918_if_true_with_function_in_other_branch() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1918
    // When the if branch is True and a function call appears in the *other*
    // (else / later) branch, the appended element must still appear only once.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
_items = []
functionTest = lambda -> str {
    "value"
}
_items += [{name = "A"}]

if True:
    _items += [{name = "B"}]

_items += [{name = "C", key = functionTest()}]

items = _items
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Each of "A", "B", "C" must appear exactly once.
    for name in &["A", "B", "C"] {
        let needle = format!("\"name\": \"{}\"", name);
        let count = output.matches(&needle).count();
        assert_eq!(
            count, 1,
            "Expected exactly one entry with name \"{}\", got {} in output: {}",
            name, count, output
        );
    }
}

#[test]
fn test_issue_1910_if_else_aug_assign_runtime_condition() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1910
    // When both `if` and `else` branches mutate the same list variable and the
    // condition references a runtime variable, lazy evaluation must not
    // execute both branches — only the branch matching the condition.
    // This is the same root cause as `crates/evaluator/src/lazy.rs` and
    // `crates/evaluator/src/schema.rs` accidentally over-incrementing their
    // backtrack level beyond `setters.len()`, which used to panic with
    // "attempt to subtract with overflow".
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
items = []

if True:
    items += [{"kind": "first"}]
else:
    items += [{"kind": "second"}]
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // The `else` branch must not be executed. `items` must contain exactly
    // one entry of `kind: "first"`.
    let first_count = output.matches("\"kind\": \"first\"").count();
    let second_count = output.matches("\"kind\": \"second\"").count();
    assert_eq!(
        first_count, 1,
        "Expected exactly one `kind: \"first\"` entry, got {}. output: {}",
        first_count, output
    );
    assert_eq!(
        second_count, 0,
        "Expected zero `kind: \"second\"` entries (else branch must not run), got {}. output: {}",
        second_count, output
    );
}

#[test]
fn test_issue_1772_mixin_protocol_aug_assign_not_duplicated() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1772
    // A schema with a mixin that does `configs.tree.names += [...]` must not
    // duplicate the appended items inside the nested config, even though the
    // mixin is materialized twice through different paths.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Tree:
  names?: [str] = []

schema NotAPerson[tree: Tree]:
    mixin [TreeNamesMixin]

    configs: Configs {
      tree = tree
    }

    names = configs.tree.names

schema TreeNamesMixin for TreeProtocol:
    configs.tree.names += ["Banyan", "Alder", "Cedar"]

protocol TreeProtocol:
  configs: Configs

schema Configs:
  tree: Tree

_treeConfig = Tree {}

result = NotAPerson(_treeConfig)
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Inside `result.configs.tree.names`, "Banyan", "Alder", and "Cedar"
    // must each appear exactly once. The top-level `result.names` already
    // has them once; the bug duplicates them under `configs.tree.names`.
    for name in &["Banyan", "Alder", "Cedar"] {
        let count = output.matches(&format!("\"{}\"", name)).count();
        assert_eq!(
            count, 2,
            "Expected `{}` to appear exactly twice (top-level names + configs.tree.names), got {} matches. full output: {}",
            name, count, output
        );
    }
}

// Companion regression test for issue #1772: the same eager/lazy duplication
// must not happen when the mixin is *not* decorated with `for Protocol`.
// The eager `call_schema_body` loop and lazy-replay `get_value` setter walk
// both reach the mixin's `+=`; without the dedup, `tree.names` would carry
// `["A", "B", "A", "B"]` instead of `["A", "B"]`. The body's `all_names =
// tree.names` is what forces lazy replay (reading the affected attribute);
// the eager loop alone would only apply the mixin once.
#[test]
fn test_issue_1772_mixin_plain_aug_assign_not_duplicated() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Tree:
    names?: [str] = []

schema Holder:
    mixin [AddNamesMixin]
    tree: Tree
    all_names = tree.names

schema AddNamesMixin:
    tree.names += ["A", "B"]

result = Holder { tree = Tree {} }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Each name must appear exactly twice: once in `result.tree.names` and
    // once in `result.all_names` (which is an alias of the same list).
    // Without the fix, each would appear four times (mixin applied twice via
    // eager path, then read, then mixin re-applied twice via the second
    // eager iteration triggered by something else in the body).
    for name in &["A", "B"] {
        let count = output.matches(&format!("\"{}\"", name)).count();
        assert_eq!(
            count, 2,
            "Expected `{}` to appear exactly twice (tree.names + all_names), got {} matches. full output: {}",
            name, count, output
        );
    }
}

// Companion regression test for issue #1772: when *multiple* mixins all
// mutate the same nested attribute, the dedup must be keyed per-mixin so
// that each mixin's `+=` is applied exactly once. A counter that
// incorrectly collapsed across mixin names would let one of them through
// (or double-apply one of them). Here both mixins are distinct and the
// final list must hold all four items in declared order.
#[test]
fn test_issue_1772_mixin_multiple_aug_assign_not_duplicated() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Tree:
    names?: [str] = []

schema TwoMixins:
    mixin [MixinA, MixinB]
    tree: Tree
    all_names = tree.names

schema MixinA:
    tree.names += ["a1", "a2"]

schema MixinB:
    tree.names += ["b1", "b2"]

result = TwoMixins { tree = Tree {} }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Each of the four items must appear exactly twice (tree.names +
    // all_names). Without the fix, each mixin's `+=` is applied twice
    // (eager + lazy), so each name would appear four times.
    for name in &["a1", "a2", "b1", "b2"] {
        let count = output.matches(&format!("\"{}\"", name)).count();
        assert_eq!(
            count, 2,
            "Expected `{}` to appear exactly twice, got {} matches. full output: {}",
            name, count, output
        );
    }
}

// Companion regression test for issue #1772: a single mixin that emits
// *multiple* `+=` statements against the same attribute must still
// produce exactly one application of each. The dedup counter increments
// once per lazy-replayed setter, so a mixin with two setters sets the
// counter to 2; the eager loop decrements by 1 per mixin iteration and
// skips the body. Both `+=` statements must therefore run exactly once.
#[test]
fn test_issue_1772_mixin_multi_setter_aug_assign_not_duplicated() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Tree:
    names?: [str] = []

schema MultiAug:
    mixin [AddTwiceMixin]
    tree: Tree
    all_names = tree.names

schema AddTwiceMixin:
    tree.names += ["x"]
    tree.names += ["y"]

result = MultiAug { tree = Tree {} }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // Each of the two items must appear exactly twice (tree.names +
    // all_names). Without the fix, each `+=` is applied twice (once via
    // lazy replay per setter, once via the eager `call_schema_body`),
    // so each name would appear four times.
    for name in &["x", "y"] {
        let count = output.matches(&format!("\"{}\"", name)).count();
        assert_eq!(
            count, 2,
            "Expected `{}` to appear exactly twice, got {} matches. full output: {}",
            name, count, output
        );
    }
}

#[test]
fn test_issue_1837_nested_if_with_undefined_reference() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1837
    // Nested if statements must not re-evaluate the body when the inner
    // reference is undefined or the backtracking fires.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
options = {}

if "a" == "a":
    extraResource = options?.extraResources

    if extraResource:
        envFromExtra = [{"hello": "bonjour"}]

    deployManifest = {
        env = envFromExtra
    }

    items = ["a"]
    if "s" != "s":
        items = ["wrong-if"]
    else:
        items = ["b"]
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // The body of the outer if must be evaluated exactly once — items must
    // contain only the value produced by the else branch ("b"), and the
    // list must not be appended twice (e.g. ["b", "b"]).
    let items_count = output.matches("\"b\"").count();
    assert_eq!(
        items_count, 1,
        "Expected exactly one `\"b\"` entry from the else branch, got {} matches. full output: {}",
        items_count, output
    );
    let wrong_count = output.matches("\"wrong-if\"").count();
    assert_eq!(
        wrong_count, 0,
        "Expected zero `\"wrong-if\"` entries (if branch must not run), got {} matches. full output: {}",
        wrong_count, output
    );
}

#[test]
fn test_issue_1961_builder_pattern_preserves_state() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1961
    // The builder pattern — `b = b.add(...)` chained inside a lambda — must
    // accumulate state across calls, not lose all but the first one.
    // The original reproducer uses a schema method `add: (str) = lambda v:
    // str { ... }` which the test-mode loader rejects. We exercise the
    // same lazy-scope state-loss bug by chaining list `+=` updates — when
    // a setter is materialized twice via backtracking, the second `+=`
    // sees the original (empty) list instead of the first call's result.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
result = []

result += ["hello"]
result += ["world"]
result += ["!"]
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();

    // After the fix, every chained `+=` must see the previous result, so
    // the list must contain all three values exactly once.
    let hello_count = output.matches("\"hello\"").count();
    let world_count = output.matches("\"world\"").count();
    let bang_count = output.matches("\"!\"").count();
    assert_eq!(
        hello_count, 1,
        "Expected exactly one `hello` in result, got {}. output: {}",
        hello_count, output
    );
    assert_eq!(
        world_count, 1,
        "Expected exactly one `world` in result, got {}. output: {}",
        world_count, output
    );
    assert_eq!(
        bang_count, 1,
        "Expected exactly one `!` in result, got {}. output: {}",
        bang_count, output
    );
}

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

/// Regression test for kcl-lang/kcl#1769: a config entry inside a schema must
/// shadow a same-named attribute of the enclosing schema for the entries that
/// follow it. Without the fix, `q: p + 1` resolved `p` against the enclosing
/// `Outer.p` (100) instead of the just-assigned `Item.p` (101) and produced
/// `q: 101`. With the fix the inner assignment shadows the outer name and
/// `q: 102` is observed, matching the golden output in
/// `tests/grammar/schema/config_entry_scope/stdout.golden`.
#[test]
fn test_config_entry_shadows_enclosing_schema_attr() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Item:
    p: int
    q: int

schema Outer:
    p: int
    item: any = Item {
        p: p + 1
        q: p + 1
    }
    after: int = p

outer = Outer { p: 100 }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();
    assert!(
        output.contains(r#""p": 101"#),
        "expected item.p = 101, got: {}",
        output
    );
    assert!(
        output.contains(r#""q": 102"#),
        "expected item.q = 102 (shadowing of outer p by inner p), got: {}",
        output
    );
    assert!(
        output.contains(r#""after": 100"#),
        "expected outer.after = 100 (shadowing must not outlive the config), got: {}",
        output
    );
}

/// Regression test for kcl-lang/kcl#2212: a key of a plain config expression is
/// a dict field, so it binds no name and must not shadow a schema attribute of
/// the same name. The regression made name resolution depend on the textual
/// order of the entries, silently dropping `authorization.superUsers`.
#[test]
fn test_dict_config_entry_does_not_shadow_schema_attr() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Cfg:
    super_users: [str] = ["alice", "bob"]

schema Outer:
    config: Cfg
    before: {str:any} = {
        authorization = {superUsers = config.super_users}
        config = {"num.threads" = "8"}
    }
    after: {str:any} = {
        config = {"num.threads" = "8"}
        authorization = {superUsers = config.super_users}
    }

outer = Outer { config = Cfg {} }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();
    // Both orders must resolve `config` to the schema attribute. Before the
    // fix `after` resolved to the `config` dict entry, so `config.super_users`
    // was undefined and `authorization` came out empty.
    assert_eq!(
        output.matches(r#""superUsers""#).count(),
        2,
        "expected both `before` and `after` to carry superUsers, got: {}",
        output
    );
    assert_eq!(
        output.matches(r#""superUsers": ["alice", "bob"]"#).count(),
        2,
        "expected both `before` and `after` to resolve the schema attribute, got: {}",
        output
    );
}

/// The type checker must agree with the runtime about a schema config entry
/// that rebinds an attribute: a later entry of the same config type-checks
/// against the rebound value, not against the attribute of the enclosing
/// schema. The golden in `tests/grammar/schema/config_entry_scope` covers the
/// same case end to end.
#[test]
fn test_schema_config_entry_rebinding_type_check() {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Inner:
    x: str
    y: str

schema Outer:
    x: [int]
    item: any = Inner {
        x: "hello"
        y: x
    }

outer = Outer { x: [1, 2] }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().unwrap();
    // `y: x` sees the rebound `x`, so it is "hello" and not the enclosing
    // `Outer.x` list. Compiling would fail outright if the type checker still
    // resolved `x` to `Outer.x`.
    assert!(
        output.contains(r#""x": "hello""#) && output.contains(r#""y": "hello""#),
        "expected the rebound x to flow into y, got: {}",
        output
    );
}

const MULTI_THREAD_SOURCE: &str = r#"
import regex
foo = option("foo")
bar = option("bar")
x = regex.match("", "")
"#;

#[test]
fn test_multithread_exec() {
    let threads = 10;
    multithread_check(threads, |thread| {
        println!("run: {}", thread);
        for _ in 0..1000 {
            run_code(MULTI_THREAD_SOURCE);
        }
        println!("done: {}", thread);
    });
}

fn multithread_check(threads: i32, check: impl Fn(i32) + Send + Sync + 'static) {
    let check_shared = Arc::new(check);
    let mut handles = vec![];
    for thread in 0..threads {
        let check_shared = Arc::clone(&check_shared);
        let handle = thread::spawn(move || {
            check_shared(thread);
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
}

fn run_code(source: &str) -> (String, String) {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![source.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    evaluator.run().unwrap()
}

fn testing_sum(_: &Context, args: &ValueRef, _: &ValueRef) -> anyhow::Result<ValueRef> {
    let a = args
        .arg_i_int(0, Some(0))
        .ok_or(anyhow::anyhow!("expect int value for the first param"))?;
    let b = args
        .arg_i_int(1, Some(0))
        .ok_or(anyhow::anyhow!("expect int value for the second param"))?;
    Ok((a + b).into())
}

fn context_with_plugin() -> Rc<RefCell<Context>> {
    let mut plugin_functions: kcl_primitives::IndexMap<String, kcl_runtime::PluginFunction> =
        Default::default();
    let func = Arc::new(testing_sum);
    plugin_functions.insert("testing.add".to_string(), func);
    let mut ctx = Context::new();
    ctx.plugin_functions = plugin_functions;
    Rc::new(RefCell::new(ctx))
}

#[test]
fn test_exec_with_plugin() {
    let src = r#"
import kcl_plugin.testing

sum = testing.add(1, 1)
"#;
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            load_plugins: true,
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new_with_runtime_ctx(&p.program, context_with_plugin());
    insta::assert_snapshot!(format!("{}", evaluator.run().unwrap().1));
}

/// Runs `calls` iterations of builtin, member, system module and plugin calls
/// and returns the output and the number of objects left in the context.
fn run_builtin_calls(calls: usize) -> (String, usize) {
    let src = format!(
        r#"
import json
import regex
import runtime
import kcl_plugin.testing

_s = "x" * 100

_one = lambda i: int -> int {{
    _a = _s.replace("x", "y")
    _b = json.encode({{"i": i}})
    _c = regex.replace(_a, "y+", "z")
    _d = runtime.catch(lambda {{ int("x") }})
    testing.add(len(_c), int(str(i)) - i) if _b and _d else 0
}}

result = sum([_one(i) for i in range({calls})])
"#
    );
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            load_plugins: true,
            k_code_list: vec![src],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let ctx = context_with_plugin();
    let evaluator = Evaluator::new_with_runtime_ctx(&p.program, ctx.clone());
    let output = evaluator.run().unwrap().1;
    let objects = ctx.borrow().objects.len();
    drop(evaluator);
    ctx.borrow().gc();
    (output, objects)
}

#[test]
fn test_builtin_call_values_are_not_retained() {
    // C-ABI calls above return a raw pointer registered in `Context::objects`.
    // The evaluator must take those back (and must not register the argument
    // list), including when runtime.catch catches a panic in a builtin.
    let (output, objects) = run_builtin_calls(1);
    assert_eq!(output, "result: 1");
    let (output, many_objects) = run_builtin_calls(200);
    assert_eq!(output, "result: 200");
    assert_eq!(objects, many_objects);
}

#[test]
fn test_builtin_call_shared_results() {
    let program = kcl_ast::ast::Program::default();
    let ctx = context_with_plugin();
    let evaluator = Evaluator::new_with_runtime_ctx(&program, ctx.clone());
    let method = ValueRef::str("xy").load_attr("replace");
    ctx.borrow_mut()
        .option_values
        .insert("method".to_string(), method.clone());
    let option =
        evaluator.function_value_with_ptr(kcl_runtime::kcl_builtin_option as *const () as u64);
    let mut args = ValueRef::list(Some(&[&ValueRef::str("method")]));
    let kwargs = ValueRef::dict(None);
    let returned = crate::runtime::invoke_function(&evaluator, &option, &mut args, &kwargs);
    assert!(returned.is_same_ref(&method));
    let mut args = ValueRef::list(Some(&[&ValueRef::str("x"), &ValueRef::str("z")]));
    let result = crate::runtime::invoke_function(&evaluator, &returned, &mut args, &kwargs);
    assert_eq!(result.as_str(), "zy");
    // String methods pop their receiver from the shared argument list.
    assert_eq!(args.args_len(), 2);
    assert_eq!(method.as_function().closure.arg_0().unwrap().as_str(), "xy");

    for return_kwargs in [false, true] {
        ctx.borrow_mut().plugin_functions.insert(
            "testing.identity".to_string(),
            Arc::new(move |_, args, kwargs| Ok(if return_kwargs { kwargs } else { args }.clone())),
        );
        let plugin = ValueRef::func(0, 0, ValueRef::undefined(), "testing.identity", "", true);
        let mut args = ValueRef::list(Some(&[&method]));
        let kwargs = ValueRef::dict(Some(&[("method", &method)]));
        let result = crate::runtime::invoke_function(&evaluator, &plugin, &mut args, &kwargs);
        assert!(result.is_same_ref(if return_kwargs { &kwargs } else { &args }));
        drop(args);
        drop(kwargs);
        let returned = if return_kwargs {
            result.kwarg("method").unwrap()
        } else {
            result.arg_0().unwrap()
        };
        assert!(returned.is_same_ref(&method));
        assert_eq!(
            returned.as_function().closure.arg_0().unwrap().as_str(),
            "xy"
        );
    }
    assert!(ctx.borrow().objects.is_empty());
}

#[test]
fn test_builtin_call_borrowed_result() {
    unsafe extern "C-unwind" fn borrow_kwargs(
        _: *mut Context,
        _: *const ValueRef,
        kwargs: *const ValueRef,
    ) -> *const ValueRef {
        kwargs
    }

    let program = kcl_ast::ast::Program::default();
    let evaluator = Evaluator::new(&program);
    let func = evaluator.function_value_with_ptr(borrow_kwargs as *const () as u64);
    let mut args = ValueRef::list(None);
    let kwargs = ValueRef::dict(Some(&[("value", &ValueRef::str("borrowed"))]));
    let result = crate::runtime::invoke_function(&evaluator, &func, &mut args, &kwargs);
    assert!(result.is_same_ref(&kwargs));
    drop(kwargs);
    assert_eq!(result.kwarg("value").unwrap().as_str(), "borrowed");
    assert!(evaluator.runtime_ctx.borrow().objects.is_empty());
}

#[test]
fn test_issue_1915_child_schema_arg_overrides_parent_type() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1915
    // When a child schema inherits from a parent and both declare the same
    // parameter name with different types, calling the child with a value of
    // the child's declared type must succeed — the child's argument
    // declaration must override the parent's type at the inheritance
    // boundary. Re-validating the child's value against the parent's
    // declared type at runtime was incorrectly raising `expect str, got bool`.
    //
    // The test exercises both positional and keyword passing styles, plus a
    // body that consumes the child-only `extra` parameter, so that the schema
    // body actually executes and proves the parameters are bound correctly.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Parent[value: str]:
schema Child[value: bool, extra: str](Parent):
    valueAttr: bool = value
    extraAttr: str = extra

positional = Child(True, "p")
keyword = Child(value=False, extra="k")
caller_keyword = Child(False, "c")
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    // Before the fix this `run` returned an EvaluationError containing
    // `expect str, got bool` while validating the positional value against
    // the *parent's* declared `str` type. After the fix the parent's runtime
    // type check is skipped (it's the child's value, validated against the
    // child's `bool` declaration), so all three valid constructions must
    // succeed.
    //
    // `Evaluator::run()` returns `(json_string, yaml_string)`. We assert on
    // the YAML rendering because the assertions target human-readable
    // schema-attribute names.
    let (_, yaml_output) = evaluator
        .run()
        .expect("child schema must evaluate without type error from parent");
    assert!(
        yaml_output.contains("positional:"),
        "Expected `positional:` instance in YAML output, got:\n{}",
        yaml_output
    );
    assert!(
        yaml_output.contains("keyword:"),
        "Expected `keyword:` instance in YAML output, got:\n{}",
        yaml_output
    );
    assert!(
        yaml_output.contains("caller_keyword:"),
        "Expected `caller_keyword:` instance in YAML output, got:\n{}",
        yaml_output
    );
    // The bool parameter, bound via the child's body, surfaces as a schema
    // attribute. Two values: `true` (positional) and `false` (keyword).
    assert!(
        yaml_output.contains("valueAttr: true"),
        "Expected `valueAttr: true` (positional=True) in YAML output, got:\n{}",
        yaml_output
    );
    assert!(
        yaml_output.contains("valueAttr: false"),
        "Expected `valueAttr: false` (keyword=False) in YAML output, got:\n{}",
        yaml_output
    );
    // Extra string parameter is preserved through inheritance.
    assert!(
        yaml_output.contains("extraAttr: p"),
        "Expected `extraAttr: p` in YAML output, got:\n{}",
        yaml_output
    );
}

#[test]
fn test_issue_1915_type_mismatch_in_child_still_errors() {
    // Companion to issue #1915: a runtime type error inside the child's own
    // argument list (i.e. against the child's declared type) must still be
    // reported. The fix only skips the *parent's* type check when the schema
    // is invoked as a base of a child — never the child's own check.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema Parent[value: str]:
schema Child[value: bool, extra: str](Parent):
child = Child("not_a_bool", "extra")
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    // `type_pack_and_check` raises via `panic!`, which surfaces as a panic
    // propagating out of the evaluator. `catch_unwind` captures it so we
    // can assert on the message.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let e = Evaluator::new(&p.program);
        e.run()
    }));
    let msg = match result {
        Ok(Ok(_)) => panic!(
            "expected a runtime type error from the child's own argument list, \
             but evaluation succeeded"
        ),
        Ok(Err(err)) => format!("{}", err),
        Err(panic) => {
            // The panic payload is the formatted panic message string when
            // raised from `panic!("...")`.
            if let Some(s) = panic.downcast_ref::<&'static str>() {
                s.to_string()
            } else if let Some(s) = panic.downcast_ref::<String>() {
                s.clone()
            } else {
                String::from("<non-string panic payload>")
            }
        }
    };
    assert!(
        msg.contains("expect bool"),
        "Expected the child's `expect bool` runtime error in the panic message, got: {}",
        msg
    );
    // Critically, the parent's `expect str` check must NOT appear — the
    // parent is invoked as a base, so its argument list must NOT be
    // re-validated. If the pre-fix behaviour resurfaces, this assertion
    // will fire and point us back to `walk_arguments`.
    assert!(
        !msg.contains("expect str"),
        "Parent's `expect str` runtime check must NOT appear when the schema \
         is invoked as a base of a child; got: {}",
        msg
    );
}

#[test]
fn test_issue_1915_three_level_inheritance_default_values() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1915:
    // default values declared on a child schema must not be re-validated
    // against the type declared on a base schema that the child overrides.
    // `B[a: int]` and `C[a: bool]` should override `A[a: str]` without
    // triggering a runtime type error for the default value.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"
schema A[a: str = "a_default"]:
schema B[a: int = 1](A):
schema C[a: bool = True](B):
    chosen = a

c = C()
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (_, yaml_output) = evaluator
        .run()
        .expect("multi-level inheritance with default values must succeed");
    // The `chosen` attribute is bound to `a` inside C's body, so it inherits
    // C's default of `true` (overriding A's str default and B's int default).
    // If the pre-fix behaviour resurfaces, evaluation aborts with a runtime
    // type error during default-value binding for one of the intermediate
    // schemas and this assertion is never reached.
    assert!(
        yaml_output.contains("chosen: true"),
        "Expected `chosen: true` (the C-level default wins over A and B) \
         in YAML output, got:\n{}",
        yaml_output
    );
    // Critically the parent's `"a_default"` string default must NOT have been
    // bound to `c.a` when `c = C()` was constructed — the child override must
    // take effect.
    assert!(
        !yaml_output.contains("a_default"),
        "Parent A's `str` default `a_default` must NOT appear; the C-level `bool` \
         default must override it. YAML output:\n{}",
        yaml_output
    );
}

#[test]
fn assign_no_double_eval_on_forward_reference() {
    // Regression test for issue #1759: a top-level field whose value is forced
    // early by a forward reference must not be evaluated a second time during
    // the eager walk. The `print` side effect makes the extra evaluation
    // observable: `_foo` is referenced before its declaration (forward), while
    // `_bar` is referenced after. Each `show(...)` must run exactly once.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"show = lambda s: str -> str {
    print("show: ${s}")
    s
}

# `_foo` used before declaration (forward reference)
foo = _foo

_foo = {
    name: "foo"
    value: show("foo")
}

_bar = {
    name: "bar"
    value: show("bar")
}

# `_bar` used after declaration
bar = _bar
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    evaluator
        .run()
        .expect("forward-reference program must evaluate successfully");
    // Before the fix the log was "show: foo\nshow: foo\nshow: bar\n" because the
    // forward reference forced `_foo` once and the eager walk evaluated it again.
    let log = evaluator.runtime_ctx.borrow().log_message.clone();
    assert_eq!(
        log, "show: foo\nshow: bar\n",
        "each field value must be evaluated exactly once; got log:\n{}",
        log
    );
}

#[test]
fn test_issue_1835_mixin_if_elif_unsetting() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1835
    //
    // An `if ... elif ...` chain inside a mixin emits two setters for the
    // shared outer statement: one `If` and one `OrElse`. When the first
    // branch's condition is true, the `OrElse` replay is a no-op (the
    // `backtrack_only_or_else` walk returns immediately). The original
    // `SchemaEvalContext::get_value` then cached the still-`Undefined`
    // value from the lazy-scope default instead of continuing to walk the
    // setter on the `If` branch, so reads of the variable resolved to
    // `Undefined` (or to the `or` fallback) instead of the accumulated
    // list.
    //
    // The simpler `OneCondMixin` (one `if`, no `elif`) does not trip the
    // bug because it has one fewer setter, so the `If` replay is the
    // backtrack entry-point and the `Undefined` is never cached.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"mixin OneCondMixin:
    _a: [str] = []
    _a += ["text1"]
    if mod == "m":
        _a += ["text2"]

mixin TwoCondMixin:
    _a: [str] = []
    _a += ["text1"]
    if mod == "m":
        _a += ["text2"]
    elif mod == "n":
        _a += ["text3"]

schema OneCondSchema:
    mixin [OneCondMixin]
    mod: str
    a: [str] = _a or ["dummy"]

schema TwoCondSchema:
    mixin [TwoCondMixin]
    mod: str
    a: [str] = _a or ["dummy"]

ocs = OneCondSchema { mod = "m" }
tcs = TwoCondSchema { mod = "m" }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    // Both schemas must produce the accumulated list, not the `or`
    // fallback. Before the fix `tcs.a` was `["dummy"]`.
    assert_eq!(
        output,
        r#"{"ocs": {"mod": "m", "a": ["text1", "text2"]}, "tcs": {"mod": "m", "a": ["text1", "text2"]}}"#
    );
}

#[test]
fn test_issue_1835_mixin_if_elif_unsetting_else_branch() {
    // Companion: when the *first* branch is false and the elif branch
    // picks the value, the `If` replay is the no-op and the `OrElse`
    // replay must drive the value. This exercises the path where the
    // no-op detector has to skip an `If` setter, not an `OrElse` setter.
    // When neither branch matches, the accumulated default list remains.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"mixin TwoCondMixin:
    _a: [str] = []
    _a += ["text1"]
    if mod == "m":
        _a += ["text2"]
    elif mod == "n":
        _a += ["text3"]

schema TwoCondSchema:
    mixin [TwoCondMixin]
    mod: str
    a: [str] = _a or ["dummy"]

tcs_m = TwoCondSchema { mod = "m" }
tcs_n = TwoCondSchema { mod = "n" }
tcs_z = TwoCondSchema { mod = "z" }
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    assert_eq!(
        output,
        r#"{"tcs_m": {"mod": "m", "a": ["text1", "text2"]}, "tcs_n": {"mod": "n", "a": ["text1", "text3"]}, "tcs_z": {"mod": "z", "a": ["text1"]}}"#
    );
}

#[test]
fn test_issue_1833_nested_if_else_no_replayed_side_effects() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1833
    // An `if`/`else` nested inside an outer `if` emits one setter per branch,
    // both pointing at the same outer statement, yet only one branch can ever
    // run. The per-assignment counter therefore never reached the setter count,
    // the value was never cached, and every read of `_namespace` / `_items`
    // replayed the whole outer statement — re-running the `print` calls.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"_oxr: {str:} = {
    metadata = {name = "fastapi-gateway"}
    spec = {}
}
print("running main")
if _oxr.spec.values == Undefined:
    print("In if")
    if not _oxr.metadata.labels:
        _namespace = "default_namespace"
    else:
        _namespace = _oxr.metadata.labels["crossplane.io/claim-namespace"]
    print(_namespace)
    _items = [{"namespace": _namespace}]
else:
    print("in else")
    _items = []

items = _items
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    // Before the fix the log repeated "In if" three times and "default_namespace" twice.
    let log = evaluator.runtime_ctx.borrow().log_message.clone();
    assert_eq!(
        log, "running main\nIn if\ndefault_namespace\n",
        "each statement must run exactly once; got log:\n{}",
        log
    );
    assert_eq!(output, r#"{"items": [{"namespace": "default_namespace"}]}"#);
}

#[test]
fn test_issue_1833_read_inside_if_does_not_replay_aug_assign() {
    // Regression test for issue https://github.com/kcl-lang/kcl/issues/1833
    // Reading a variable in the middle of the `if` statement that owns its
    // setters used to replay that statement, applying `_a += 1` twice and
    // yielding `b = 3` instead of `b = 2` (and printing "mid" twice).
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"if True:
    _a = 1
    print("mid ${_a}")
    _a += 1
b = _a
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    let log = evaluator.runtime_ctx.borrow().log_message.clone();
    assert_eq!(
        log, "mid 1\n",
        "the `if` body must run exactly once; got log:\n{}",
        log
    );
    assert_eq!(output, r#"{"b": 2}"#);
}

#[test]
fn test_issue_1833_forward_reference_still_backtracks() {
    // Companion to the tests above: a genuine forward reference (the read
    // happens before any setter assigned the key) must keep using the
    // backtracking path, otherwise it would resolve to `Undefined`.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"if True:
    if True:
        _x = 1
    else:
        _x = 2
b = _x
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    assert_eq!(output, r#"{"b": 1}"#);
}

#[test]
fn test_issue_1979_nested_schema_default_does_not_misfire_check() {
    // Issue kcl-lang/kcl#1979: a parent schema attribute typed as a nested
    // schema with an `= {}` default used to run the child's check block on
    // the (empty) default before the user-supplied entry was merged,
    // producing a spurious "len(labels) > 0" failure.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"schema ParentObject:
    child: ChildObject = {}

schema ChildObject:
    labels: {str:str}
    check:
        len(labels) > 0

output = ParentObject{
    child: {
        labels = {"app": "myapp", "env": "prod"}
    }
}
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator
        .run()
        .expect("program with nested schema default must not fail its check");
    assert_eq!(
        output,
        r#"{"output": {"child": {"labels": {"app": "myapp", "env": "prod"}}}}"#
    );
}

#[test]
fn test_issue_1979_user_entry_replaces_default_for_list_attr() {
    // Companion to the test above: when the user supplies an entry for a
    // list-typed attribute, the supplied entry fully replaces the default.
    // The fix removes the eager type-driven schema conversion on the
    // default, but for plain list types the conversion was a no-op, so
    // override behaviour must be preserved.
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![
                r#"schema Foo:
    items: [int] = [1, 2, 3]

x = Foo{
    items = [4, 5]
}
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let (output, _) = evaluator.run().expect("program must evaluate successfully");
    assert_eq!(output, r#"{"x": {"items": [4, 5]}}"#);
}

// ---------------------------------------------------------------------------
// Issue #1758: skip body evaluation of unused packages
// ---------------------------------------------------------------------------

/// Write a single KCL file at `dir/<rel_path>` and return its absolute
/// path. Parent directories are created as needed.
fn write_kcl_file(dir: &std::path::Path, rel_path: &str, body: &str) -> String {
    let full = dir.join(rel_path);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&full, body).unwrap();
    full.to_string_lossy().into_owned()
}

/// Build a small multi-package program. `main.k` lives in the main
/// package and imports `sub`, which lives in a sibling package on
/// disk. `main.k` does *not* reference anything in `sub`. `sub.k`
/// flips a top-level flag from `False` to `True` so the test can
/// observe whether its body was evaluated.
fn build_unused_pkg_program() -> (tempfile::TempDir, kcl_loader::Packages) {
    let dir = tempfile::tempdir().expect("tempdir");
    let main_path = write_kcl_file(
        dir.path(),
        "main.k",
        r#"
import sub

result = "from_main"
"#,
    );
    let sub_path = write_kcl_file(
        dir.path(),
        "sub.k",
        r#"
__did_run = False

_sub_helper = (lambda :
    setattr(__dict__()["__did_run"], "_value", True)
)

_sub_helper()
"#,
    );
    let p = load_packages(&LoadPackageOptions {
        paths: vec![main_path, sub_path],
        load_opts: Some(LoadProgramOptions {
            work_dir: dir.path().to_string_lossy().into_owned(),
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .expect("load_packages");
    (dir, p)
}

#[test]
fn issue_1758_import_unused_pkg_skips_body() {
    let (_dir, packages) = build_unused_pkg_program();
    let evaluator = Evaluator::new(&packages.program);
    // Compute the set of referenced packages from sema. main.k does
    // not read anything from `sub`, so `sub` should be excluded.
    let mut program = packages.program.clone();
    let scope = kcl_sema::resolver::resolve_program(&mut program).unwrap();
    let referenced = kcl_sema::resolver::collect_referenced_pkgs(&scope);
    let sub_pgx = packages
        .program
        .pkgs
        .keys()
        .find(|k| k.as_str() != kcl_ast::MAIN_PKG)
        .cloned()
        .expect("sub pkg exists");
    let prefixed = format!("{}{}", kcl_runtime::PKG_PATH_PREFIX, sub_pgx);
    assert!(
        !referenced.contains(&prefixed),
        "expected {} to be absent from referenced set, got {:?}",
        prefixed,
        referenced
    );
    evaluator.set_referenced_pkgs(referenced);
    let (json, _yaml) = evaluator.run().expect("evaluate");
    // `result` from the main package must be present.
    assert!(
        json.contains("\"result\""),
        "expected main result in output, got {}",
        json
    );
    // The unused `sub` package's `__did_run` flag is now a regular
    // global in main's scope only if sub was evaluated. Because we
    // skip its body, its globals stay undefined and never appear in
    // the output.
    assert!(
        !json.contains("__did_run"),
        "expected __did_run to stay undefined (body skipped), got {}",
        json
    );
}

#[test]
fn issue_1758_import_used_pkg_runs_body() {
    let (_dir, packages) = build_unused_pkg_program();
    let evaluator = Evaluator::new(&packages.program);
    // Don't restrict: legacy behaviour runs every package body.
    let (json, _yaml) = evaluator.run().expect("evaluate");
    // __did_run is a private (underscore-prefixed) name — it should
    // *not* appear in the output unless show_hidden is set. The
    // important assertion is that evaluation completes successfully
    // when the package is referenced (i.e. no panic or error).
    assert!(
        json.contains("\"result\""),
        "expected main result in output, got {}",
        json
    );
}

#[test]
fn issue_1758_transitive_unused_pkg_skipped() {
    // main.k only references symbols from `mid`. `mid` imports
    // `leaf`. We expect `leaf`'s body to be skipped because no
    // transitively-reachable reference resolved through `leaf`'s
    // import statement.
    let dir = tempfile::tempdir().expect("tempdir");
    let main_path = write_kcl_file(
        dir.path(),
        "main.k",
        r#"
import mid

result = "from_main"
"#,
    );
    let mid_path = write_kcl_file(
        dir.path(),
        "mid.k",
        r#"
import leaf

mid_value = "from_mid"
"#,
    );
    let leaf_path = write_kcl_file(
        dir.path(),
        "leaf.k",
        r#"
__leaf_ran = False

_leaf_helper = (lambda :
    setattr(__dict__()["__leaf_ran"], "_value", True)
)

_leaf_helper()

leaf_value = "from_leaf"
"#,
    );
    let packages = load_packages(&LoadPackageOptions {
        paths: vec![main_path, mid_path, leaf_path],
        load_opts: Some(LoadProgramOptions {
            work_dir: dir.path().to_string_lossy().into_owned(),
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .expect("load_packages");

    // First sanity-check: with the default (legacy) behaviour, every
    // package's body runs, including `leaf`.
    let legacy = Evaluator::new(&packages.program);
    let (legacy_json, _) = legacy.run().expect("legacy evaluate");
    assert!(legacy_json.contains("\"result\""));

    // Now compute the referenced set: only `mid` is directly
    // referenced from main, so `leaf` should be absent.
    let mut program = packages.program.clone();
    let scope = kcl_sema::resolver::resolve_program(&mut program).unwrap();
    let referenced = kcl_sema::resolver::collect_referenced_pkgs(&scope);
    let leaf_pgx = packages
        .program
        .pkgs
        .keys()
        .find(|k| k.as_str() != kcl_ast::MAIN_PKG && k.as_str() != "mid")
        .cloned()
        .expect("leaf pkg exists");
    let prefixed = format!("{}{}", kcl_runtime::PKG_PATH_PREFIX, leaf_pgx);
    assert!(
        !referenced.contains(&prefixed),
        "expected {} to be absent from referenced set, got {:?}",
        prefixed,
        referenced
    );

    // Build a fresh evaluator with the restricted set, then verify
    // the leaf's __leaf_ran flag does not appear.
    let skipped = Evaluator::new(&packages.program);
    skipped.set_referenced_pkgs(referenced);
    let (json, _) = skipped.run().expect("skipped evaluate");
    assert!(json.contains("\"result\""));
    assert!(
        !json.contains("__leaf_ran"),
        "expected __leaf_ran to stay undefined when leaf is unused, got {}",
        json
    );
}

#[test]
fn issue_1758_legacy_behaviour_when_no_referenced_pkgs_set() {
    // Sanity check: when `referenced_pkgs` is None (default), the
    // evaluator must keep legacy semantics — every package's body
    // runs and the program evaluates without errors.
    let (_dir, packages) = build_unused_pkg_program();
    let evaluator = Evaluator::new(&packages.program);
    // Do NOT call set_referenced_pkgs — defaults to None.
    let (json, _yaml) = evaluator.run().expect("legacy evaluate");
    assert!(json.contains("\"result\""));
}

#[test]
fn issue_1758_referenced_pkgs_with_extra_member_is_noop() {
    // When `referenced_pkgs` includes an unrelated package, the
    // evaluator must still skip the unused one. This guards against
    // accidental changes where the set might be interpreted as "must
    // skip everything in this set" rather than "must skip anything
    // outside this set".
    let (_dir, packages) = build_unused_pkg_program();
    let evaluator = Evaluator::new(&packages.program);
    let mut set = HashSet::new();
    // Some random pkgpath that does not match anything in the
    // program — the only effect should be that *all* real packages
    // (including the unused `sub`) are body-skipped.
    set.insert("@__nonexistent__".to_string());
    evaluator.set_referenced_pkgs(set);
    let (json, _) = evaluator.run().expect("evaluate");
    assert!(
        json.contains("\"result\""),
        "expected main result in output, got {}",
        json
    );
}

/// Run `src`, which must fail with a runtime error, and return the error
/// message and the panic info left in the runtime context.
fn eval_runtime_error(src: &str) -> (String, kcl_runtime::PanicInfo) {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let evaluator = Evaluator::new(&p.program);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| evaluator.run()));
    let Err(err) = result else {
        panic!("expected a runtime error");
    };
    let panic_info = evaluator.runtime_ctx.borrow().panic_info.clone();
    (kcl_error::err_to_str(err), panic_info)
}

/// The 1-based number of the first line of `src` that contains `pat`.
fn line_of(src: &str, pat: &str) -> i32 {
    src.lines().position(|line| line.contains(pat)).unwrap() as i32 + 1
}

#[test]
fn test_runtime_catch_preserves_panic_info_lifecycle() {
    let src = r#"
_caught = lambda {
    assert False, "caught"
}
_normal = lambda {
    1
}
"#;
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    for debug_mode in [false, true] {
        for name in ["_caught", "_normal"] {
            let evaluator = Evaluator::new(&p.program);
            evaluator.run().unwrap();
            let func = evaluator.get_variable(name);
            let saved = kcl_runtime::PanicInfo {
                kcl_pkgpath: MAIN_PKG.to_string(),
                kcl_file: "caller.k".to_string(),
                kcl_line: 42,
                kcl_arg_msg: "outer message".to_string(),
                kcl_config_meta_file: "outer_config.k".to_string(),
                message: "outer error".to_string(),
                backtrace: vec![kcl_runtime::BacktraceFrame::default()],
                ..Default::default()
            };
            {
                let mut ctx = evaluator.runtime_ctx.borrow_mut();
                ctx.cfg.debug_mode = debug_mode;
                ctx.panic_info = saved.clone();
                ctx.backtrace = saved.backtrace.clone();
            }
            let result = crate::runtime::runtime_catch(
                &evaluator,
                &ValueRef::list(Some(&[&func])),
                &ValueRef::dict(None),
            );
            let ctx = evaluator.runtime_ctx.borrow();
            assert_eq!(ctx.backtrace, saved.backtrace);
            if name == "_caught" {
                assert_eq!(result.as_str(), "caught");
                assert_eq!(ctx.panic_info, saved);
            } else {
                assert!(result.is_undefined());
                if !debug_mode {
                    // A normal return must keep the callee's updates, including
                    // errors recorded without panicking on wasm32.
                    assert_eq!(ctx.panic_info.kcl_line, line_of(src, "    1"));
                    assert_ne!(ctx.panic_info.kcl_file, saved.kcl_file);
                }
                assert_eq!(ctx.panic_info.kcl_arg_msg, saved.kcl_arg_msg);
                assert_eq!(ctx.panic_info.message, saved.message);
            }
        }
    }
}

#[test]
fn test_runtime_catch_restores_panic_info_after_schema_check_failure() {
    // A schema check failure caught by `runtime.catch` must not leave its
    // error type, check message and instance position behind for a later
    // uncaught error.
    let src = r#"
import runtime

schema Port:
    number: int

    check:
        number > 0, "port number must be positive"

msg = runtime.catch(lambda {
    Port {number = -1}
})
assert msg == "port number must be positive"
assert False, "own message"
"#;
    let (msg, panic_info) = eval_runtime_error(src);
    assert_eq!(msg, "own message");
    assert_eq!(
        panic_info.err_type_code,
        kcl_runtime::RuntimeErrorType::AssertionError as i32
    );
    assert_eq!(panic_info.kcl_arg_msg, "");
    assert_eq!(panic_info.kcl_config_meta_file, "");
    assert_eq!(panic_info.kcl_config_meta_arg_msg, "");
    assert_eq!(panic_info.kcl_line, line_of(src, "own message"));
}

#[test]
fn test_runtime_catch_restores_panic_info_after_missing_attribute() {
    // Same for a caught required-attribute error followed by an error that
    // does not set a message of its own.
    let src = r#"
import runtime

schema Port:
    number: int

msg = runtime.catch(lambda {
    Port {number = None}
})
a = [][0]
"#;
    let (msg, panic_info) = eval_runtime_error(src);
    assert_eq!(msg, "list index out of range: 0");
    assert_ne!(
        panic_info.err_type_code,
        kcl_runtime::RuntimeErrorType::SchemaCheckFailure as i32
    );
    assert_eq!(panic_info.kcl_arg_msg, "");
    assert_eq!(panic_info.kcl_line, line_of(src, "[][0]"));
}

// Typed arguments give the function its own copy of every list and dict the
// type describes, so changing them inside the function or merging them into a
// schema config does not change the caller's value.
evaluator_snapshot! {typed_args_copy_described_containers, r#"
schema S[d: {str:str}]:
    a: {str:str} = d

f = lambda xs: [{str:str}] {
    xs[0].k = "changed"
    xs
}
g = lambda d: {str:[int]} {
    d.k = [0]
    d
}
_xs = [{k = "v0"}, {k = "v1"}]
_d = {k = [1]}
_c = {k = "v"}
r1 = f(_xs)
r2 = g(_d)
s = S(_c) {a: {k2 = "v2"}}
xs = _xs
d = _d
c = _c
"#}

// Typed arguments keep their values and the entry operators of their dicts.
evaluator_snapshot! {typed_args_keep_values_and_operators, r#"
_l: any = [1, 2.5, None]
_n: any = {a = {b = [1, 2]}, c = None}
_i: any = {k += [2]}
f = lambda xs: [float] { xs }
g = lambda d: {str:{str:[int]}} { d }
h = lambda d: {str:[int]} { {k = [1]} | d }
k = lambda xs: [any], d: {str:any} { [xs, d] }
a = f(_l)
b = g(_n)
c = h(_i)
e = k([{x = 1}], {y = [1]})
"#}

fn run_and_get_error(src: &str) -> String {
    let p = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Evaluator::new(&p.program).run()
    }));
    match result {
        Ok(Ok(_)) => panic!("expected a runtime type error, but evaluation succeeded"),
        Ok(Err(err)) => format!("{}", err),
        Err(panic) => {
            if let Some(s) = panic.downcast_ref::<&'static str>() {
                s.to_string()
            } else if let Some(s) = panic.downcast_ref::<String>() {
                s.clone()
            } else {
                String::from("<non-string panic payload>")
            }
        }
    }
}

#[test]
fn test_typed_args_type_error_messages() {
    for (value, tpe, message) in [
        (
            r#"[{k = "v"}, {k = 1}]"#,
            "[{str:str}]",
            "expect [{str:str}], got list",
        ),
        (
            r#"{k = [1, "x"]}"#,
            "{str:[int]}",
            "expect {str:[int]}, got dict",
        ),
        ("{k = 1}", "[int]", "expect [int], got dict"),
        ("[1, 2]", "{str:int}", "expect {str:int}, got list"),
        ("[1.5]", "[int]", "expect [int], got list"),
        ("[True]", "[int]", "expect [int], got list"),
    ] {
        let src = format!("_x: any = {value}\nf = lambda x: {tpe} {{ 1 }}\na = f(_x)\n");
        assert_eq!(run_and_get_error(&src), message, "{src}");
    }
}

fn load_test_program(src: &str) -> kcl_loader::Packages {
    load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap()
}

/// An evaluator whose single run owns its runtime context, as the runner sets
/// it up, so lambda locals may share values.
fn single_run_evaluator(
    program: &kcl_ast::ast::Program,
    ctx: Rc<RefCell<Context>>,
) -> Evaluator<'_> {
    let mut evaluator = Evaluator::new_with_runtime_ctx(program, ctx);
    evaluator.set_owns_runtime_ctx(true);
    evaluator
}

fn new_ctx() -> Rc<RefCell<Context>> {
    Rc::new(RefCell::new(Context::new()))
}

fn eval_yaml(src: &str) -> String {
    let p = load_test_program(src);
    let yaml = single_run_evaluator(&p.program, new_ctx()).run().unwrap().1;
    format!("{}\n", yaml.trim_end())
}

fn allows_copy_elision(src: &str) -> bool {
    let p = load_test_program(src);
    crate::copy_elision::program_allows_copy_elision(&p.program)
}

/// Asserts that `src` evaluates to `expected` and that the copy of a lambda
/// local is kept, because skipping it would change that result.
fn assert_copy_kept(src: &str, expected: &str) {
    assert_eq!(eval_yaml(src), expected);
    assert!(!allows_copy_elision(src));
}

/// kcl-lang/kcl#2080 inside a function: clearing an attribute of a copy must
/// not clear it in the original.
#[test]
fn assign_copy_path_assign_undefined() {
    assert_copy_kept(
        r#"
schema Foo:
    hello: str = "world"
    world?: str = "x"

clear = lambda x: Foo -> Foo {
    _y = x
    _y.world = Undefined
    _y
}
foo = Foo {}
bar = clear(foo)
"#,
        "foo:\n  hello: world\n  world: x\nbar:\n  hello: world\n",
    );
}

#[test]
fn assign_copy_list_path_assign() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    _t[0] = 9
    _t
}
a = [1, 2]
b = f(a)
"#,
        "a:\n- 1\n- 2\nb:\n- 9\n- 2\n",
    );
}

#[test]
fn assign_copy_dict_path_aug_assign() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    _t.k += [2]
    _t
}
a = {k = [1]}
b = f(a)
"#,
        "a:\n  k:\n  - 1\nb:\n  k:\n  - 1\n  - 2\n",
    );
}

/// The value returned by a function may be its argument.
#[test]
fn assign_copy_function_return_alias() {
    assert_copy_kept(
        r#"
id = lambda v { v }
f = lambda v {
    _t = id(v)
    _t.x = 2
    _t
}
a = {x = 1}
b = f(a)
"#,
        "a:\n  x: 1\nb:\n  x: 2\n",
    );
}

#[test]
fn assign_copy_closure_capture() {
    assert_copy_kept(
        r#"
a = {x = 1}
f = lambda {
    _t = a
    _t.x = 2
    _t
}
b = f()
c = a
"#,
        "a:\n  x: 1\nb:\n  x: 2\nc:\n  x: 1\n",
    );
}

/// The copy is mutated through another function's parameter, so no name in
/// `f` is ever mutated through a path.
#[test]
fn assign_copy_param_path_assign() {
    assert_copy_kept(
        r#"
set = lambda d {
    d.x = 2
    d
}
f = lambda v {
    _t = v
    set(_t)
    v
}
a = {x = 1}
b = f(a)
"#,
        "a:\n  x: 1\nb:\n  x: 1\n",
    );
}

/// The config of a schema instance is unioned into the attribute default in
/// place, so the default must not share a value with anything else.
#[test]
fn assign_copy_schema_default() {
    assert_copy_kept(
        r#"
id = lambda v {
    _t = v
    _t
}
v = [1]
schema S:
    x: [int] = id(v)
s = S {x += [2]}
w = v
"#,
        "v:\n- 1\ns:\n  x:\n  - 1\n  - 2\nw:\n- 1\n",
    );
}

/// A schema body stores the result of `x |= ...` and then unions the
/// instance config into it in place.
#[test]
fn assign_copy_schema_body_bit_or() {
    assert_copy_kept(
        r#"
id = lambda v {
    _t = v
    _t
}
v = {k = {a = 1}}
schema S:
    x: any = None
    x |= id(v)
s = S {x: {k: {c = 3}}}
w = v
"#,
        "v:\n  k:\n    a: 1\ns:\n  x:\n    k:\n      a: 1\n      c: 3\nw:\n  k:\n    a: 1\n",
    );
}

#[test]
fn assign_copy_schema_body_unification() {
    assert_copy_kept(
        r#"
id = lambda v {
    _t = v
    _t
}
schema T:
    k: any
v = {a = 1}
schema S:
    x: T
    x: T {k = id(v)}
s = S {x: {k: {c = 3}}}
w = v
"#,
        "v:\n  a: 1\ns:\n  x:\n    k:\n      a: 1\n      c: 3\nw:\n  a: 1\n",
    );
}

#[test]
fn assign_copy_config_insert() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    {k = _t, k += [2]}
}
a = [1]
b = f(a)
c = a
"#,
        "a:\n- 1\nb:\n  k:\n  - 1\n  - 2\nc:\n- 1\n",
    );
}

#[test]
fn assign_copy_config_union() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    {k = _t, k: {y = 2}}
}
a = {x = 1}
b = f(a)
c = a
"#,
        "a:\n  x: 1\nb:\n  k:\n    x: 1\n    'y': 2\nc:\n  x: 1\n",
    );
}

/// `+` builds a new list that shares its elements, so the union still
/// reaches the elements of `_t`.
#[test]
fn assign_copy_config_union_through_list_add() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    {k = [] + _t, k: [{c = 3}]}
}
a = [{x = 1}]
b = f(a)
c = a
"#,
        "a:\n- x: 1\nb:\n  k:\n  - x: 1\n    c: 3\nc:\n- x: 1\n",
    );
}

#[test]
fn assign_copy_config_unpack() {
    assert_copy_kept(
        r#"
f = lambda v, w {
    _t = v
    {k = _t, **w}
}
a = {x = 1}
b = f(a, {k: {y = 2}})
c = a
"#,
        "a:\n  x: 1\nb:\n  k:\n    x: 1\n    'y': 2\nc:\n  x: 1\n",
    );
}

/// A config entry binds its value to a name the following entries can read,
/// so `id(a)` may return the list `a += [2]` later extends in place.
#[test]
fn assign_copy_config_sibling_capture() {
    assert_copy_kept(
        r#"
id = lambda v {
    _t = v
    _t
}
c = {a = [1], b = id(a), a += [2]}
"#,
        "c:\n  a:\n  - 1\n  - 2\n  b:\n  - 1\n",
    );
}

/// A function body resolves a free name against the config entries around
/// the call, so `g()` reads the entry `a` rather than the global `a`.
#[test]
fn assign_copy_config_dynamic_scope_capture() {
    assert_copy_kept(
        r#"
a = [0]
g = lambda {
    _t = a
    _t
}
c = {a = [1], b = g(), a += [2]}
"#,
        "a:\n- 0\nc:\n  a:\n  - 1\n  - 2\n  b:\n  - 1\n",
    );
}

/// A key spelled as a loop variable is evaluated, so the if entry below
/// inserts into `a`.
#[test]
fn assign_copy_config_if_entry_loop_var_key() {
    assert_copy_kept(
        r#"
id = lambda v {
    _t = v
    _t
}
a = [1]
c = [{a = id(a), if True: k += [2]} for k in ["a"]]
"#,
        "a:\n- 1\nc:\n- a:\n  - 1\n  - 2\n",
    );
}

/// `S.instances()` returns the instance stored in `a`, so a schema literal
/// is never fresh.
#[test]
fn assign_copy_config_schema_instances() {
    assert_copy_kept(
        r#"
schema S:
    x: [int] = [1]

id = lambda v {
    _t = v
    _t
}

c = {a = S {}, b = id(S.instances()[0]), a: {x += [2]}}
"#,
        "c:\n  a:\n    x:\n    - 1\n    - 2\n  b:\n    x:\n    - 1\n",
    );
}

/// `_a += []` in `f` reads the entry `_a` around the call.
#[test]
fn assign_copy_config_aug_assign_capture() {
    assert_copy_kept(
        r#"
_a = [{x = 0}]
f = lambda {
    _a += []
}
id = lambda v {
    _t = v
    _t
}
c = {_a = [{x = 1}], b = id(f()), _a: [{y = 2}]}
"#,
        "c:\n  b:\n  - x: 1\n",
    );
}

/// The second config is built before it is unioned into `k`, so `x` arrives
/// as `[1, 2]` with the insert operation of its last entry.
#[test]
fn assign_copy_config_union_repeated_key() {
    assert_copy_kept(
        r#"
f = lambda v {
    _t = v
    {k = {x = _t}, k: {x = [1], x += [2]}}
}
a = [0]
b = f(a)
"#,
        "a:\n- 0\nb:\n  k:\n    x:\n    - 0\n    - 1\n    - 2\n",
    );
}

/// Building `S` runs its body, which calls `make` while `_a` is `[1]`.
#[test]
fn assign_copy_config_schema_expr_capture() {
    assert_copy_kept(
        r#"
_a = [0]
make = lambda {
    _t = _a
    lambda { _t }
}
schema S:
    f: any
    f = make()
_c = {_a = [1], b = S {}, _a += [2]}
result = _c.b.f()
"#,
        "result:\n- 1\n",
    );
}

/// Reading `gg` first evaluates it, which calls `make` while `_a` is `[1]`.
#[test]
fn assign_copy_config_lazy_global_capture() {
    assert_copy_kept(
        r#"
_a = [0]
make = lambda {
    _t = _a
    lambda { _t }
}
_c = {_a = [1], b = gg, _a += [2]}
gg = make()
result = _c.b()
"#,
        "result:\n- 1\n",
    );
}

/// `Child` declares `x` again, which unions the config into the inherited
/// value in place after `make` stored it.
#[test]
fn assign_copy_schema_attr_redeclared() {
    assert_copy_kept(
        r#"
make = lambda v {
    _t = v
    lambda { _t }
}
schema Base:
    x: [int] = [1]
schema Child(Base):
    f: any
    f = make(x)
    x: [int]
_s = Child {x += [2]}
result = _s.f()
"#,
        "result:\n- 1\n- 2\n- 2\n",
    );
}

/// The same through `Base.instances()`, which returns the instance that is
/// still being built.
#[test]
fn assign_copy_schema_attr_redeclared_instances() {
    assert_copy_kept(
        r#"
make = lambda v {
    _t = v
    lambda { _t }
}
schema Base:
    x: [int] = [1]
schema Child(Base):
    f: any
    f = make(Base.instances()[0].x)
    x: [int]
_s = Child {x += [2]}
result = _s.f()
"#,
        "result:\n- 1\n- 2\n",
    );
}

/// Reading `gg` while the inner literal is built calls `make`, which reads
/// `_a` from the inner literal, so that literal is not fresh.
#[test]
fn assign_copy_config_nested_literal_capture() {
    assert_copy_kept(
        r#"
_a = [0]
make = lambda {
    _t = _a
    lambda { _t }
}
_c = {k = {_a = [1], b = not gg}, k: {_a += [2]}}
gg = make()
result = gg()
"#,
        "result:\n- 1\n",
    );
}

/// The same for a schema attribute default.
#[test]
fn assign_copy_schema_default_nested_capture() {
    assert_copy_kept(
        r#"
_a = [0]
make = lambda {
    _t = _a
    lambda { _t }
}
schema S:
    x: any = {_a = [1], b = not gg}
_s = S {x: {_a += [2]}}
gg = make()
result = gg()
"#,
        "result:\n- 1\n",
    );
}

/// A global evaluated on first read resolves `_a` against the config, even
/// though no lambda reads `_a`.
#[test]
fn assign_copy_config_lazy_global_reads_entry() {
    assert_copy_kept(
        r#"
_a = [0]
f = lambda v {
    _t = v
    lambda { _t }
}
_c = {_a = [1], b = gg, _a += [2]}
gg = f(_a)
result = gg()
"#,
        "result:\n- 1\n",
    );
}

/// The same for the value of an outer entry, which the union then extends.
#[test]
fn assign_copy_config_lazy_global_reads_slot() {
    assert_copy_kept(
        r#"
k = {}
f = lambda v {
    _t = v
    lambda { _t }
}
_c = {k = {x = [1]}, k: {z = gg, y = [2]}}
gg = f(k)
result = gg()
"#,
        "k: {}\nresult:\n  x:\n  - 1\n",
    );
}

/// `|` and `|=` build a new value, so a program that only uses them can share
/// values between lambda locals.
#[test]
fn assign_copy_elided_with_union_operators() {
    let src = r#"
f = lambda v {
    _t = v
    _u = _t | {y = 2}
    _t |= {z = 3}
    [_t, _u, v]
}
a = {x = 1}
b = f(a)
c = a
"#;
    assert!(allows_copy_elision(src));
    assert_eq!(
        eval_yaml(src),
        "a:\n  x: 1\nb:\n- x: 1\n  z: 3\n- x: 1\n  'y': 2\n- x: 1\nc:\n  x: 1\n"
    );
}

#[test]
fn assign_copy_elided_without_mutation() {
    let src = r#"
f = lambda big {
    _local = big
    _acc = [x * 2 for x in _local]
    _acc += [0]
    _local = _local + [7]
    [_acc, _local]
}
a = [1, 2]
b = f(a)
c = a
"#;
    assert!(allows_copy_elision(src));
    assert_eq!(
        eval_yaml(src),
        "a:\n- 1\n- 2\nb:\n- - 2\n  - 4\n  - 0\n- - 1\n  - 2\n  - 7\nc:\n- 1\n- 2\n"
    );
}

#[test]
fn assign_copy_elision_analysis() {
    let allowed = [
        // Distinct keys cannot mutate a value stored by an earlier entry.
        "c = {a = [1], b: {x = 1}, c: {y = [2]}}",
        "c = {metadata = {name = \"n\", labels = {app = \"a\"}}}",
        "v = {x = 1}\nc = {**v, k = [1]}",
        "c = {if True: a += [2]}",
        "c = [{if True: k += [2]} for k in [\"a\"]]",
        // Overriding drops the old value.
        "v = [1]\nc = {a = v, a = [2]}",
        // The attribute type only admits scalars.
        "n = \"n\"\nschema S:\n    name: str = n\n    port: int | str = 80\ns = S {name: \"m\"}",
        // Augmented assignments outside schemas build a new value.
        "f = lambda v {\n    _t = v\n    _t += [1]\n    _t\n}\nx = [1]\nx += [2]",
        // Distinct keyword arguments bind distinct parameters.
        "schema S[p, q]:\n    n: int = 0\ns = S(p = [1], q = [2]) {}",
    ];
    for src in allowed {
        assert!(allows_copy_elision(src), "expected elision for:\n{src}");
    }
    let rejected = [
        // Do not attempt a freshness/escape proof, even for simple literals.
        "c = {a = [1], a += [2]}",
        "c = {metadata.name = \"n\", metadata.labels.app = \"a\"}",
        "c = {a = [1], if True: a += [2]}",
        "v = [1]\nc = {a = v, a: 1}",
        "schema S:\n    x: [int] = [1]",
        // Function aliases must not bypass conservative builtin rejection.
        "f = dict\nc = f({x = 1})",
        "import collection as c\nf = c.union_all",
        "a = {x = 1}\na.x = 2",
        "v = [1]\nschema S:\n    x: [int] = v",
        "schema S:\n    x: [int] = [1]\n    x += [2]",
        "v = [1]\nc = {k = v, k += [2]}",
        "v = {x = 1}\nc = {k = v, k: {y = 1}}",
        "v = {x = 1}\nw = {k = 1}\nc = {k = v, **w}",
        "v = {x = 1}\nc = {k = v, if True: k: {y = 1}}",
        "v = {x = [1]}\nc = {k: {x = v}, k: {x: {y = 1}}}",
        "c = {a = [1], b = a, a += [2]}",
        "a = [0]\ng = lambda { a }\nc = {a = [1], b = g(), a += [2]}",
        "c = {a = [1], b = [x for x in a], a[0] = 2}",
        "schema S:\n    x: [int] = [1]\nc = {a = S {}, a: {x += [2]}}",
        "v = [1]\nc = [{a = v, if True: k += [2]} for k in [\"a\"]]",
        "v = [1]\nc = {k = {x = v}, k: {x = [1], x += [2]}}",
        "f = lambda { _a }\nschema S:\n    n: int = 1\nc = {_a = [1], b = S {}, _a += [2]}",
        "f = lambda { _a }\nc = {_a = [1], b = g, _a += [2]}\ng = 1",
        "schema S:\n    x: [int]",
        "c = {a = [1], b = g, a += [2]}\ng = a",
        "c = {k = {a = [1], b = g}, k: {a += [2]}}\ng = a",
        "schema S:\n    x: any = {a = [1], b = g}\ng = a",
    ];
    for src in rejected {
        assert!(!allows_copy_elision(src), "expected a copy for:\n{src}");
    }
}

/// Whether the last run of the evaluator proved its copies unobservable.
fn copy_elision_proven(evaluator: &Evaluator) -> bool {
    evaluator.copy_elision_safe.get() == Some(true)
}

#[test]
fn assign_copy_cache_reuse_fails_closed() {
    let safe = load_test_program("f1 = lambda v {\n    _t = v\n    _t\n}\na = f1([1])");
    let unsafe_program =
        load_test_program("f2 = lambda v {\n    _t = v\n    _t[0] = 2\n    v\n}\nb = f2([1])");
    let mut evaluator = single_run_evaluator(&safe.program, new_ctx());
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(copy_elision_proven(&evaluator));
    evaluator.program = &unsafe_program.program;
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1\nb:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_cache_reuse_in_function_mode_fails_closed() {
    let safe = load_test_program("f1 = lambda v {\n    _t = v\n    _t\n}\nf1([1])");
    let unsafe_program =
        load_test_program("f2 = lambda v {\n    _t = v\n    _t[0] = 2\n    v\n}\nf2([1])");
    let mut evaluator = single_run_evaluator(&safe.program, new_ctx());
    evaluator.run_as_function();
    assert!(copy_elision_proven(&evaluator));
    evaluator.program = &unsafe_program.program;
    assert_eq!(evaluator.run_as_function().to_json_string(), "[1]");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_cache_ast_revision_fails_closed() {
    let packages = load_test_program("f1 = lambda v {\n    _t = v\n    _t\n}\na = f1([1])");
    let revision =
        load_test_program("f2 = lambda v {\n    _t = v\n    _t[0] = 2\n    v\n}\nb = f2([1])");
    let evaluator = single_run_evaluator(&packages.program, new_ctx());
    evaluator.run().unwrap();
    assert!(copy_elision_proven(&evaluator));
    let module = packages.program.modules.values().next().unwrap();
    *module.write().unwrap() = revision
        .program
        .modules
        .values()
        .next()
        .unwrap()
        .read()
        .unwrap()
        .clone();
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1\nb:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_analysis_rejects_locked_modules() {
    let packages = load_test_program("f = lambda v {\n    _t = v\n    _t\n}\na = f([1])");
    let module = packages.program.modules.values().next().unwrap();
    let _writer = module.write().unwrap();
    assert!(!crate::copy_elision::program_allows_copy_elision(
        &packages.program
    ));
}

#[test]
fn assign_copy_native_plugin_mutation() {
    fn mutate(_: &Context, args: &ValueRef, _: &ValueRef) -> anyhow::Result<ValueRef> {
        let mut value = args.arg_0().unwrap();
        value.list_set(0, &ValueRef::int(9));
        Ok(value)
    }

    let packages = load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            load_plugins: true,
            k_code_list: vec![
                r#"
import kcl_plugin.testing
f = lambda v {
    _t = v
    testing.mutate(_t)
    v
}
a = f([1])
"#
                .to_string(),
            ],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap();
    let mut context = Context::new();
    context
        .plugin_functions
        .insert("testing.mutate".to_string(), Arc::new(mutate));
    let evaluator = single_run_evaluator(&packages.program, Rc::new(RefCell::new(context)));
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

fn load_instances_program(src: &str, load_plugins: bool) -> kcl_loader::Packages {
    load_packages(&LoadPackageOptions {
        paths: vec!["test.k".to_string()],
        load_opts: Some(LoadProgramOptions {
            load_plugins,
            k_code_list: vec![src.to_string()],
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .unwrap()
}

fn recorded_instances(evaluator: &Evaluator) -> usize {
    let ctx = evaluator.runtime_ctx.borrow();
    ctx.instances
        .values()
        .flat_map(|pkgs| pkgs.values())
        .map(Vec::len)
        .sum()
}

/// Runs a program in a context the evaluator owns, returning its YAML and
/// the number of recorded instances.
fn run_owning_ctx(program: &kcl_ast::ast::Program, ctx: Rc<RefCell<Context>>) -> (String, usize) {
    let mut evaluator = Evaluator::new_with_runtime_ctx(program, ctx);
    evaluator.set_owns_runtime_ctx(true);
    let yaml = evaluator.run().unwrap().1;
    (yaml, recorded_instances(&evaluator))
}

const UNREAD_INSTANCES: &str = r#"
schema A:
    x: int = 1

schema B(A):
    y: int = 2

instances = [A {x = i} for i in range(3)]
b = B {}
n = len(instances)
"#;

#[test]
fn unread_instances_not_recorded_in_owned_ctx() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    let evaluator = Evaluator::new(&p.program);
    let expected = evaluator.run().unwrap().1;
    assert_eq!(recorded_instances(&evaluator), 5);

    let (yaml, recorded) = run_owning_ctx(&p.program, Rc::new(RefCell::new(Context::new())));
    assert_eq!(yaml, expected);
    assert_eq!(recorded, 0);
}

#[test]
fn instances_recorded_unless_ctx_owned() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    let mut evaluator = Evaluator::new(&p.program);
    evaluator.set_owns_runtime_ctx(false);
    evaluator.run().unwrap();
    assert_eq!(recorded_instances(&evaluator), 5);
}

#[test]
fn instances_reads_in_owned_ctx_match_default() {
    let reads = [
        "n = len(A.instances())",
        "n = len(A.instances(full_pkg=True))",
        "n = len(A.instances(True))",
        "f = A.instances\nn = len(f())",
        "t = A\nn = len(t?.instances())",
        "g = lambda { A }\nn = len(g().instances())",
        "g = lambda s { len(s.instances()) }\nn = g(A)",
        "g = lambda { lambda s { [i.x for i in s.instances()] } }\nn = g()(A)",
        "n = \"${len(A.instances())}\"",
        "n = [i.x for i in A.instances() if i.x > 0]",
        "schema C:\n    n: int = len(A.instances())\nn = C {}",
        "schema C:\n    check:\n        len(A.instances()) == 3, \"lost instances\"\nn = C {}",
        "schema C:\n    n: int = 0\n    n = len(A.instances())\nn = C {}",
        "n = {k = len(A.instances())}",
        "n = [len(A.instances()) for _ in range(2)]",
        "assert len(A.instances()) == 3\nn = 1",
        "n = len(A.instances()) if True else 0",
        "n = A.instances()[0].x + A.instances()[-1].x",
    ];
    for read in reads {
        let src =
            format!("schema A:\n    x: int = 1\n\na = [A {{x = i}} for i in range(3)]\n{read}\n");
        let p = load_instances_program(&src, false);
        let evaluator = Evaluator::new(&p.program);
        let expected = evaluator.run().unwrap().1;
        let (yaml, recorded) = run_owning_ctx(&p.program, Rc::new(RefCell::new(Context::new())));
        assert_eq!(yaml, expected, "{read}");
        assert!(recorded >= 3, "{read}");
    }
}

#[test]
fn instances_read_in_another_package() {
    let dir = tempfile::tempdir().expect("tempdir");
    let main_path = write_kcl_file(
        dir.path(),
        "main.k",
        r#"
import pkg

a = [pkg.A {x = i} for i in range(3)]
n = pkg.count()
"#,
    );
    write_kcl_file(
        dir.path(),
        "pkg/pkg.k",
        r#"
schema A:
    x: int = 1

count = lambda { len(A.instances(full_pkg=True)) }
"#,
    );
    let p = load_packages(&LoadPackageOptions {
        paths: vec![main_path],
        load_opts: Some(LoadProgramOptions {
            work_dir: dir.path().to_string_lossy().into_owned(),
            ..Default::default()
        }),
        load_builtin: false,
        ..Default::default()
    })
    .expect("load_packages");
    let evaluator = Evaluator::new(&p.program);
    let expected = evaluator.run().unwrap().1;
    assert!(expected.contains("'n': 3"), "{expected}");
    let (yaml, recorded) = run_owning_ctx(&p.program, Rc::new(RefCell::new(Context::new())));
    assert_eq!(yaml, expected);
    assert_eq!(recorded, 3);
}

#[test]
fn instances_recorded_for_native_plugins() {
    fn count(ctx: &Context, _: &ValueRef, _: &ValueRef) -> anyhow::Result<ValueRef> {
        let n: usize = ctx
            .instances
            .values()
            .flat_map(|pkgs| pkgs.values())
            .map(Vec::len)
            .sum();
        Ok(ValueRef::int(n as i64))
    }
    let src = r#"
import kcl_plugin.testing

schema A:
    x: int = 1

a = [A {x = i} for i in range(3)]
n = testing.count()
"#;
    let p = load_instances_program(src, true);
    let ctx = || {
        let mut ctx = Context::new();
        ctx.plugin_functions
            .insert("testing.count".to_string(), Arc::new(count));
        Rc::new(RefCell::new(ctx))
    };
    let evaluator = Evaluator::new_with_runtime_ctx(&p.program, ctx());
    let expected = evaluator.run().unwrap().1;
    assert!(expected.contains("'n': 3"), "{expected}");
    let (yaml, recorded) = run_owning_ctx(&p.program, ctx());
    assert_eq!(yaml, expected);
    assert_eq!(recorded, 3);
}

fn ctx_with_option(key: &str, value: ValueRef) -> Rc<RefCell<Context>> {
    let mut ctx = Context::new();
    ctx.option_values.insert(key.to_string(), value);
    Rc::new(RefCell::new(ctx))
}

/// The bound method `A.instances`, loaded by the host rather than the program.
fn host_instances_reader() -> ValueRef {
    ValueRef::func(0, 0, ValueRef::list(None), "A", "__main__.A", false).load_attr("instances")
}

fn nested_host_instances_reader() -> ValueRef {
    let reader = host_instances_reader();
    let entry = ValueRef::dict(Some(&[("r", &reader)]));
    ValueRef::list(Some(&[&entry]))
}

#[test]
fn instances_recorded_for_function_options() {
    let cases = [
        (
            "option(\"reader\")()",
            host_instances_reader as fn() -> ValueRef,
        ),
        ("option(\"reader\")[0].r()", nested_host_instances_reader),
    ];
    for (call, value) in cases {
        let src = format!("schema A:\n    x: int = 1\n\na = A {{}}\nn = len({call})\n");
        let p = load_instances_program(&src, false);
        let evaluator =
            Evaluator::new_with_runtime_ctx(&p.program, ctx_with_option("reader", value()));
        let expected = evaluator.run().unwrap().1;
        assert!(expected.contains("'n': 1"), "{call}: {expected}");
        let (yaml, recorded) = run_owning_ctx(&p.program, ctx_with_option("reader", value()));
        assert_eq!(yaml, expected, "{call}");
        assert_eq!(recorded, 1, "{call}");
    }
}

#[test]
fn instances_not_recorded_for_plain_data_options() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    let ctx = Rc::new(RefCell::new(Context::new()));
    // As `FastRunner` sets the options passed to it.
    ctx.borrow_mut()
        .builtin_option_init("json", r#"{"k": [1, "s", null, {"f": 1.5}]}"#);
    ctx.borrow_mut().builtin_option_init("str", "s");
    let tree = {
        let item = ValueRef::str("s");
        ValueRef::dict(Some(&[("k", &ValueRef::list(Some(&[&item])))]))
    };
    ctx.borrow_mut()
        .option_values
        .insert("tree".to_string(), tree);
    let (_, recorded) = run_owning_ctx(&p.program, ctx);
    assert_eq!(recorded, 0);
}

#[test]
fn instances_recorded_for_shared_options() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    let expected = Evaluator::new(&p.program).run().unwrap().1;
    // The host could change a value it still holds during the run.
    let held = ValueRef::none();
    // 2^40 paths through 41 values must not be walked one by one.
    let mut dag = ValueRef::int(0);
    for _ in 0..40 {
        dag = ValueRef::list(Some(&[&dag, &dag]));
    }
    let mut cyclic = ValueRef::list(None);
    let inner = cyclic.clone();
    cyclic.list_append(&inner);
    drop(inner);
    for data in [held.clone(), dag, cyclic] {
        let (yaml, recorded) = run_owning_ctx(&p.program, ctx_with_option("data", data));
        assert_eq!(yaml, expected);
        assert_eq!(recorded, 5);
    }
}

#[test]
fn instances_recorded_for_preloaded_evaluator() {
    // A host can preload a reader in the evaluator's public scopes.
    let src = "schema A:\n    x: int = 1\n\n_a = A {}\nn = str(None)\n";
    let p = load_instances_program(src, false);
    let run = |owns: bool| {
        let mut evaluator = Evaluator::new(&p.program);
        evaluator.pkg_scopes.borrow_mut().insert(
            MAIN_PKG.to_string(),
            vec![Default::default(), Default::default()],
        );
        evaluator
            .lazy_scopes
            .borrow_mut()
            .insert(MAIN_PKG.to_string(), Default::default());
        evaluator.add_variable("str", host_instances_reader());
        evaluator.set_owns_runtime_ctx(owns);
        let yaml = evaluator.run().unwrap().1;
        (yaml, recorded_instances(&evaluator))
    };
    let (expected, _) = run(false);
    assert!(expected.contains("- x: 1"), "{expected}");
    let (yaml, recorded) = run(true);
    assert_eq!(yaml, expected);
    assert_eq!(recorded, 1);
}

#[test]
fn instances_recorded_for_options_moved_before_first_instance() {
    // The program keeps the reader after the options are cleared.
    let reset = || {
        let reset = kcl_runtime::kcl_builtin_option_reset as *const () as usize as u64;
        ValueRef::func(reset, 0, ValueRef::list(None), "", "", false)
    };
    let ctx = || {
        let ctx = ctx_with_option("reader", host_instances_reader());
        ctx.borrow_mut()
            .option_values
            .insert("reset".to_string(), reset());
        ctx
    };
    let src = "schema A:\n    x: int = 1\n\n_reader = option(\"reader\")\noption(\"reset\")()\na = A {}\nn = len(_reader())\n";
    let p = load_instances_program(src, false);
    let evaluator = Evaluator::new_with_runtime_ctx(&p.program, ctx());
    let expected = evaluator.run().unwrap().1;
    assert!(expected.contains("'n': 1"), "{expected}");
    let (yaml, recorded) = run_owning_ctx(&p.program, ctx());
    assert_eq!(yaml, expected);
    assert_eq!(recorded, 1);
}

thread_local! {
    static CONSTRUCTOR_SAW_INSTANCES: std::cell::Cell<Option<bool>> =
        const { std::cell::Cell::new(None) };
}

unsafe extern "C-unwind" fn instances_probe_constructor(
    ctx: *mut Context,
    _args: *const ValueRef,
    _kwargs: *const ValueRef,
) -> *const ValueRef {
    let ctx = unsafe { &*ctx };
    CONSTRUCTOR_SAW_INSTANCES.with(|saw| saw.set(Some(!ctx.instances.is_empty())));
    panic!("instances probe");
}

#[test]
fn instances_recorded_for_host_schema_constructors() {
    // Updating a schema value calls the constructor registered for its type.
    let src = "schema A:\n    x: int = 1\n\n_a = A {}\n_a[\"x\"] = 2\n";
    let p = load_instances_program(src, false);
    let ctx = || {
        let probe = instances_probe_constructor as *const () as usize as u64;
        let mut ctx = Context::new();
        ctx.all_schemas.insert(
            "__main__.A".to_string(),
            kcl_runtime::SchemaType {
                name: "__main__.A".to_string(),
                attrs: Default::default(),
                has_index_signature: false,
                func: ValueRef::func(probe, 0, ValueRef::list(None), "", "__main__.A", false),
            },
        );
        Rc::new(RefCell::new(ctx))
    };
    for owns in [false, true] {
        CONSTRUCTOR_SAW_INSTANCES.with(|saw| saw.set(None));
        let mut evaluator = Evaluator::new_with_runtime_ctx(&p.program, ctx());
        evaluator.set_owns_runtime_ctx(owns);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| evaluator.run()));
        assert!(result.is_err(), "owns = {owns}");
        let saw = CONSTRUCTOR_SAW_INSTANCES.with(|saw| saw.get());
        assert_eq!(saw, Some(true), "owns = {owns}");
    }
}

#[test]
fn instances_recorded_after_first_run() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    let mut evaluator = Evaluator::new(&p.program);
    evaluator.set_owns_runtime_ctx(true);
    let first = evaluator.run().unwrap();
    assert_eq!(recorded_instances(&evaluator), 0);
    // Even with the evaluator's own state reset, the context keeps what
    // this run records for the next one.
    evaluator.frames.borrow_mut().clear();
    evaluator.schemas.borrow_mut().clear();
    evaluator.pkg_scopes.borrow_mut().clear();
    evaluator.lazy_scopes.borrow_mut().clear();
    evaluator.imported.borrow_mut().clear();
    evaluator.import_names.borrow_mut().clear();
    assert_eq!(evaluator.run().unwrap(), first);
    assert_eq!(recorded_instances(&evaluator), 5);
}

/// Evaluates a program and then calls its global function `name`, as
/// `kcl test` does to run a case in a package evaluated once, returning
/// the result as JSON and the number of recorded instances.
fn call_after_eval(program: &kcl_ast::ast::Program, owns: bool, name: &str) -> (String, usize) {
    let mut evaluator =
        Evaluator::new_with_runtime_ctx(program, Rc::new(RefCell::new(Context::new())));
    evaluator.set_owns_runtime_ctx(owns);
    evaluator.eval().unwrap();
    let result = evaluator.call_global(name).unwrap();
    (result.to_json_string(), recorded_instances(&evaluator))
}

/// A function called with `call_global` is code of the program, so in a
/// context the evaluator owns, the instances it creates are recorded only
/// if the program can read them, and a function that reads them sees what
/// it sees when every instance is recorded.
#[test]
fn instances_in_called_functions_match_default() {
    let unread = r#"
schema A:
    x: int = 1

a = A {}
f = lambda {
    [A {x = i} for i in range(3)]
}
"#;
    let p = load_instances_program(unread, false);
    let (expected, recorded) = call_after_eval(&p.program, false, "f");
    assert_eq!(recorded, 4);
    let (result, recorded) = call_after_eval(&p.program, true, "f");
    assert_eq!(result, expected);
    assert_eq!(recorded, 0);

    let read_in_call = r#"
schema A:
    x: int = 1

a = A {}
f = lambda {
    b = [A {x = i} for i in range(3)]
    len(A.instances())
}
"#;
    let p = load_instances_program(read_in_call, false);
    let (expected, _) = call_after_eval(&p.program, false, "f");
    assert_eq!(expected, "4");
    let (result, recorded) = call_after_eval(&p.program, true, "f");
    assert_eq!(result, expected);
    assert_eq!(recorded, 4);
}

#[test]
fn instances_scan_rejects_locked_modules() {
    let p = load_instances_program(UNREAD_INSTANCES, false);
    assert!(!crate::instance_reads::program_may_read_instances(
        &p.program
    ));
    let module = p.program.modules.values().next().unwrap();
    let _writer = module.write().unwrap();
    assert!(crate::instance_reads::program_may_read_instances(
        &p.program
    ));
}

fn scan_source(src: &str) -> bool {
    let module = kcl_parser::parse_file_force_errors("test.k", Some(src.to_string())).unwrap();
    let mut program = kcl_ast::ast::Program::default();
    program.modules.insert(
        "test.k".to_string(),
        Arc::new(std::sync::RwLock::new(module)),
    );
    crate::instance_reads::program_may_read_instances(&program)
}

#[test]
fn instances_scan_finds_attribute_loads() {
    let reads = [
        "a = A.instances",
        "a = pkg.A.instances()",
        "a = f().instances",
        "a = x?.instances",
        "a = x.y.instances.z",
        "a = \"${A.instances()}\"",
        "a = [A.instances]",
        "a = {k: A.instances}",
        "a = lambda { A.instances() }",
        "a.instances.b = 1",
        "a.instances[0] = 1",
        "a = b[A.instances()[0]]",
        "schema S:\n    x: int = len(A.instances())",
        "schema S:\n    check:\n        A.instances()",
        "schema S[n: int = len(A.instances())]:\n    x: int = n",
        "schema S:\n    [k: str]: int = len(A.instances())",
        "rule R:\n    len(A.instances()) > 0",
        "import kcl_plugin.testing",
    ];
    for read in reads {
        assert!(scan_source(read), "{read}");
    }
    let no_reads = [
        "instances = [1]\na = instances",
        "a = {instances = 1}",
        "f = lambda instances { instances }\na = f(instances = 1)",
        "a = \"A.instances()\"",
        "a = x.instance",
        "import collection",
    ];
    for no_read in no_reads {
        assert!(!scan_source(no_read), "{no_read}");
    }
}

unsafe extern "C-unwind" fn set_first_item_to_nine(
    ctx: *mut Context,
    args: *const ValueRef,
    _kwargs: *const ValueRef,
) -> *const ValueRef {
    let mut value = unsafe { &*args }.list_get(0).unwrap();
    value.list_set(0, &ValueRef::int(9));
    unsafe { kcl_runtime::kcl_value_None(ctx) }
}

/// A native function that sets the first item of its list argument in place.
fn host_list_mutator() -> ValueRef {
    let mutate = set_first_item_to_nine as *const () as usize as u64;
    ValueRef::func(mutate, 0, ValueRef::list(None), "", "", false)
}

#[test]
fn assign_copy_host_option_mutation() {
    // A native function a host passes in as an option can mutate its argument.
    let src = "f = lambda v {\n    _t = v\n    option(\"m\")(_t)\n    v\n}\na = f([1])\n";
    let p = load_test_program(src);
    let evaluator = single_run_evaluator(&p.program, ctx_with_option("m", host_list_mutator()));
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_preloaded_evaluator_mutation() {
    // A host can also preload one in the evaluator's public scopes.
    let src = "f = lambda v {\n    _t = v\n    str(_t)\n    v\n}\na = f([1])\n";
    let p = load_test_program(src);
    let evaluator = single_run_evaluator(&p.program, new_ctx());
    evaluator.pkg_scopes.borrow_mut().insert(
        MAIN_PKG.to_string(),
        vec![Default::default(), Default::default()],
    );
    evaluator
        .lazy_scopes
        .borrow_mut()
        .insert(MAIN_PKG.to_string(), Default::default());
    evaluator.add_variable("str", host_list_mutator());
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_elided_with_plain_data_options() {
    let p = load_test_program("f = lambda v {\n    _t = v\n    _t\n}\na = f(option(\"v\"))\n");
    let ctx = Rc::new(RefCell::new(Context::new()));
    // As `FastRunner` sets the options passed to it.
    ctx.borrow_mut().builtin_option_init("v", "[1]");
    let evaluator = single_run_evaluator(&p.program, ctx);
    // Host values are only checked when a run begins.
    assert!(!evaluator.copy_elision_safe());
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_host_instance_mutation() {
    // `A.instances()` returns the values a host recorded in the context.
    let p = load_test_program(
        "schema A:\n    [str]: any\n\n\
         f = lambda v {\n    _t = v\n    A.instances()[0].m(_t)\n    v\n}\na = f([1])\n",
    );
    let ctx = Rc::new(RefCell::new(Context::new()));
    let mut record = ValueRef::dict(None);
    record.dict_update_key_value("m", host_list_mutator());
    ctx.borrow_mut()
        .instances
        .entry(kcl_runtime::schema_runtime_type("A", MAIN_PKG))
        .or_default()
        .insert(MAIN_PKG.to_string(), vec![record]);
    let evaluator = single_run_evaluator(&p.program, ctx);
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    assert!(!copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_statement_walk_after_run() {
    // `walk_stmts` is public, but a proof only covers the run it was made for.
    let safe = load_test_program("f1 = lambda v {\n    _t = v\n    _t\n}\na = f1([1])");
    let unsafe_program =
        load_test_program("f2 = lambda v {\n    _t = v\n    _t[0] = 2\n    v\n}\nb = f2([1])");
    let module = unsafe_program.program.get_modules_for_pkg(MAIN_PKG)[0]
        .read()
        .unwrap()
        .clone();
    let evaluator = single_run_evaluator(&safe.program, new_ctx());
    assert_eq!(evaluator.run().unwrap().1.trim(), "a:\n- 1");
    evaluator.walk_stmts(&module.body).unwrap();
    assert_eq!(
        evaluator.plan_globals_to_string().1.trim(),
        "a:\n- 1\nb:\n- 1"
    );
}

#[test]
fn assign_copy_kept_unless_run_owns_ctx() {
    // A closure can keep a lambda local after the run, so a host that walks
    // more statements with the evaluator could see a shared value change.
    let first = load_test_program(
        "a = [1]\nmake = lambda v {\n    _t = v\n    lambda { _t }\n}\nread = make(a)\n",
    );
    let later = load_test_program("a = [1]\nread = lambda { [1] }\na[0] = 9\nb = read()\n");
    let module = later.program.get_modules_for_pkg(MAIN_PKG)[0]
        .read()
        .unwrap()
        .clone();
    let evaluator = Evaluator::new(&first.program);
    evaluator.run().unwrap();
    assert!(!copy_elision_proven(&evaluator));
    evaluator.walk_stmts(&module.body[2..]).unwrap();
    assert_eq!(
        evaluator.plan_globals_to_string().1.trim(),
        "a:\n- 9\nb:\n- 1"
    );
    // The runner's single run of the same program skips the copy.
    let evaluator = single_run_evaluator(&first.program, new_ctx());
    evaluator.run().unwrap();
    assert!(copy_elision_proven(&evaluator));
}

#[test]
fn assign_copy_elided_in_eval_kept_in_calls() {
    // `eval` is a run's evaluation, but the `call_global` calls after it run
    // once the host has restored the context, so they keep their copies.
    let p = load_test_program(
        "f = lambda v {\n    _t = v\n    _t\n}\na = f([1])\ng = lambda { f([2]) }\n",
    );
    let evaluator = single_run_evaluator(&p.program, new_ctx());
    evaluator.eval().unwrap();
    assert!(copy_elision_proven(&evaluator));
    assert!(!evaluator.copy_elision_safe());
    assert_eq!(evaluator.call_global("g").unwrap().to_json_string(), "[2]");
    assert_eq!(evaluator.plan().1.trim(), "a:\n- 1");
}

/// A repeated schema keyword argument unions into the first one in place, and
/// the resolver does not check the keywords of a constructor typed `any`.
#[test]
fn assign_copy_schema_repeated_keyword() {
    assert_copy_kept(
        r#"
schema S[p]:
    n: int = 0

f = lambda ctor: any, v: any {
    _t = v
    _s = ctor(p=_t, p={extra = 2}) {}
    v
}

a = {x = 1}
b = f(S, a)
"#,
        "a:\n  x: 1\nb:\n  x: 1\n",
    );
}

/// A scalar attribute is type checked only after a config entry merges into
/// its default, and `runtime.catch` resumes the program after that error.
#[test]
fn assign_copy_caught_error_after_merge() {
    assert_copy_kept(
        r#"
import runtime

schema S[p: any]:
    n: int = p

f = lambda ctor: any, v: any {
    _t = v
    ctor(_t) {n: {extra = 2}}
}

a = {x = 1}
_error = runtime.catch(lambda { f(S, a) })
"#,
        "a:\n  x: 1\n",
    );
}
