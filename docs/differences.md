# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-instantiator` and
`doctrine/instantiator` 2.1.0. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | PHP knows every class that is loaded or can be autoloaded. | A class is known after `register_class()` declared it, with its flags (`internal()`, `final_class()`, `abstract_class()`). | Rust has no classes that can be found by name at run time. | `instantiator_test.rs::testInstantiationFromNonExistingClass` |
| 2 | The classes of PHP itself, such as `ArrayObject` and `PharException`, exist. | The program declares those that it needs. Their objects are stand-ins. | They belong to PHP extensions, not to this library. | `instantiator_test.rs::testCanInstantiate` |
| 3 | A final class that extends a class of PHP is instantiated with `unserialize()`, which runs `__wakeup()`, `__unserialize()` or `Serializable::unserialize()`. | The `new_instance()` factory of the class makes the instance. What these methods do belongs in the factory. The serialized strings are not built. | There is no object layout that a serialized string could fill. | `instantiator_test.rs::testExceptionOnUnSerializationException`, `vectors.rs::names_as_php` |
| 4 | A class without `__clone()` is made once, and then cloned. | The factory runs each time. A blank instance is equal to a clone of one. | A `php_value` object is a shared handle that cannot be cloned in general. | `instantiator_test.rs::testInstancesAreNotCloned`, `vectors.rs::names_as_php` |
| 5 | The message about a notice names the PHP file and line of the notice. | It names the file `native code` and the line 0. | An error of the compatibility crate has no file and line. | `vectors.rs::names_as_php` |
| 6 | `instantiate()` throws. | It returns `Err(InstantiatorError)`, which holds one of the two exceptions of the library or what PHP itself throws. | Rust has no exceptions. | `invalid_argument_exception_test.rs`, `unexpected_value_exception_test.rs` |
