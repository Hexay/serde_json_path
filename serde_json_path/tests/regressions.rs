//! Regression tests for reported issues

use serde_json::json;
use serde_json_path::JsonPath;
#[cfg(feature = "trace")]
use test_log::test;

// This test is meant for issue #49, which can be found here:
// https://github.com/hiltontj/serde_json_path/issues/49
#[test]
fn issue_49() {
    let value = json!({"a": 1, "b": 2});
    let path = JsonPath::parse("$[?(@.a == 2)]").expect("parses JSONPath");
    assert!(path.query(&value).is_empty());
}

// This test is meant for issue #60, which can be found here:
// https://github.com/hiltontj/serde_json_path/issues/60
#[test]
fn issue_60() {
    let value = json!([{"foo": "bar"}, {"foo": "biz"}]);
    let path = JsonPath::parse("$[? match(@.foo, '|')]").expect("parses JSONPath");
    assert!(path.query(&value).is_empty());
}

#[test]
fn large_integers_are_compared_exactly() {
    let value = json!([9007199254740992_i64, 9007199254740993_i64]);
    let path = JsonPath::parse("$[?@ == 9007199254740993]").expect("parses JSONPath");
    assert_eq!(path.query(&value).all(), [&value[1]]);
    let path = JsonPath::parse("$[?@ < 9007199254740993]").expect("parses JSONPath");
    assert_eq!(path.query(&value).all(), [&value[0]]);
}

#[test]
fn nested_numbers_are_compared_by_value() {
    let value = json!({ "a": [{ "n": 1 }], "b": [{ "n": 1.0 }] });
    let path = JsonPath::parse("$[?@ == $.a]").expect("parses JSONPath");
    assert_eq!(path.query(&value).all().len(), 2);
}
