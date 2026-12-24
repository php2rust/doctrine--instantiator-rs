//! Replays what `Instantiator` did with class names in PHP 8.4.27
//! (`oracle/recorders/instantiator.php`, `scripts/record.sh`): each name is
//! instantiated twice. The classes of the recorder are declared here; what
//! its `__wakeup()` methods do is in the classes' factories.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the class registry's factories and php-value's `Object` are `Arc`s: PHP objects are shared"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::error_handler::{self, ErrorLevel};
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_instantiator::exception::{ExceptionInterface, InstantiatorError};
use php2rs_doctrine_instantiator::{Instantiator, InstantiatorInterface};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, register_class};
use serde_json::{Value as Json, json};

use crate::support::declare_assets;

/// A final class that extends `Exception`: `unserialize()` makes its
/// instances, so `wakeup` runs.
fn waking(
    class: &'static str,
    wakeup: impl Fn() -> Result<(), Thrown> + Send + Sync + 'static,
) -> ClassInfo {
    ClassInfo::class(class)
        .extends("Exception")
        .final_class()
        .new_instance(Arc::new(move || {
            wakeup()?;
            let object: Object = Arc::new(GenericObject::new(class.to_owned(), PhpArray::new()));
            Ok(object)
        }))
}

fn declare_classes() {
    // ArrayObject is one of PHP's classes there.
    declare_assets();
    let list = PhpArray::list(vec![Value::Int(1), Value::Int(2)]);
    let calls = AtomicUsize::new(0);
    for info in [
        ClassInfo::class("App\\Plain")
            .property(
                PropertyInfo::typed("name", "string", false)
                    .default_value(Value::from("anonymous")),
            )
            .property(
                PropertyInfo::typed("list", "array", false).default_value(Value::Array(list)),
            ),
        ClassInfo::class("App\\FinalPlain")
            .final_class()
            .property(PropertyInfo::typed("name", "string", true).default_value(Value::Null)),
        ClassInfo::class("App\\UncloneablePlain")
            .property(PropertyInfo::typed("clones", "int", false).default_value(Value::Int(0))),
        ClassInfo::class("App\\AbstractPlain").abstract_class(),
        ClassInfo::interface("App\\PlainInterface"),
        ClassInfo::trait_("App\\PlainTrait"),
        ClassInfo::enumeration("App\\PlainEnum", Vec::new()),
        ClassInfo::class("App\\FinalInternalChild")
            .extends("ArrayObject")
            .final_class(),
        waking("App\\ThrowsException", || {
            Err(Thrown::new("DomainException", "no wakeup", 7))
        }),
        waking("App\\ThrowsError", || {
            Err(Thrown::new("Error", "an error", 8))
        }),
        waking("App\\ThrowsLater", move || {
            if calls.fetch_add(1, Ordering::SeqCst) > 0 {
                return Err(Thrown::new("DomainException", "the second time", 9));
            }
            Ok(())
        }),
        waking("App\\RaisesNotice", || {
            error_handler::trigger(ErrorLevel::UserNotice, "a notice")
        }),
        ClassInfo::class("DomainException")
            .internal()
            .extends("LogicException"),
    ] {
        register_class(info);
    }
}

fn to_json(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Int(int) => json!(int),
        Value::String(string) => json!(String::from_utf8_lossy(string.as_bytes())),
        Value::Array(array) => array.iter().map(|(_, value)| to_json(value)).collect(),
        other => panic!("not in the recording: {other:?}"),
    }
}

fn properties(object: &Object) -> Json {
    let properties = object.properties();
    let pairs = properties.iter().map(|(name, value)| {
        let name = match name {
            Key::Str(name) => String::from_utf8_lossy(name.as_bytes()).into_owned(),
            Key::Int(index) => index.to_string(),
        };
        (name, to_json(value))
    });
    Json::Object(pairs.collect())
}

fn thrown(thrown: &Thrown) -> Json {
    let message = String::from_utf8_lossy(thrown.message.as_bytes()).replace(
        "in file \"native code\" at line \"0\"",
        "in file \"FILE\" at line \"LINE\"",
    );
    json!({ "class": thrown.class, "message": message, "code": thrown.code })
}

fn result(result: &Result<Object, InstantiatorError>) -> Json {
    match result {
        Ok(object) => json!({ "object": object.class(), "properties": properties(object) }),
        Err(error) => json!({
            "thrown": thrown(&error.to_thrown()),
            "previous": error
                .as_exception_interface()
                .and_then(ExceptionInterface::get_previous)
                .map(thrown),
        }),
    }
}

#[test]
fn names_as_php() {
    declare_classes();
    let data: Json = serde_json::from_str(include_str!("data/instantiator.json")).unwrap();
    let cases = data["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 27);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let results = [(); 2].map(|()| Instantiator::new().instantiate(name));
        let same = match &results {
            [Ok(first), Ok(second)] => Some(Arc::ptr_eq(first, second)),
            _ => None,
        };
        let actual =
            json!({ "name": name, "results": results.each_ref().map(result), "same": same });
        assert_eq!(*case, actual, "{name:?}");
    }
}
