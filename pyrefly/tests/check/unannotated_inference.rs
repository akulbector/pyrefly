/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::test::util::TestEnv;
use crate::testcase;

testcase!(
    test_attribute_type_from_every_method,
    r#"
from typing import assert_type
class Obj:
    def __init__(self):
        self.val = None
    def set(self):
        self.val = 3
assert_type(Obj().val, int | None)

class Mixed:
    def __init__(self):
        self.x = 0
    def set(self):
        self.x = "a"
assert_type(Mixed().x, int | str)
"#,
);

testcase!(
    test_attribute_type_from_every_method_keeps_annotation,
    r#"
from typing import assert_type
class Obj:
    def __init__(self):
        self.val: int | None = None
    def set(self):
        self.val = "a"  # E: `Literal['a']` is not assignable to attribute `val` with type `int | None`
assert_type(Obj().val, int | None)
"#,
);

testcase!(
    test_attribute_type_from_every_method_self_reference,
    r#"
from typing import assert_type
class Counter:
    def __init__(self):
        self.count = 0
    def inc(self):
        self.count = self.count + 1
    def inc2(self):
        self.count += 1
assert_type(Counter().count, int)
"#,
);

testcase!(
    test_attribute_empty_container_from_method_calls,
    r#"
from typing import Any, assert_type
class Bag:
    def __init__(self):
        self.items = []
        self.seen = set()
        self.unused = []
    def add(self, v: int, name: str):
        self.items.append(v)
        self.seen.add(name)
        len(self.unused)
assert_type(Bag().items, list[int])
assert_type(Bag().seen, set[str])
assert_type(Bag().unused, list[Any])
"#,
);

// `pop`, `get` and `remove` read a container, so their arguments are not its elements.
testcase!(
    test_attribute_empty_container_from_reading_calls,
    r#"
from typing import Any, assert_type
class Graph:
    def __init__(self):
        self.nodes = {}
        self.order = []
    def remove(self, key: str):
        self.nodes.pop(key, None)
        self.order.remove(key)
    def find(self, key: str):
        return self.nodes.get(key, None)
assert_type(Graph().nodes, dict[Any, Any])
assert_type(Graph().order, list[Any])
"#,
);

testcase!(
    test_attribute_empty_container_from_several_calls,
    r#"
from typing import assert_type
class Bag:
    def __init__(self):
        self.items = []
        self.items.append(0)
    def add(self, n: int):
        self.items.append(n)
    def add_first(self, n: int):
        self.items.insert(0, n)
assert_type(Bag().items, list[int])
"#,
);

// Correct code that the class cannot see, such as code in another module, may add values of any of
// the types that the calls add. So calls that add values of different types, or of a union type,
// give the container no element type.
testcase!(
    test_attribute_empty_container_from_calls_of_different_types,
    r#"
from typing import Any, assert_type
class Bag:
    def __init__(self):
        self.mixed = []
        self.optional = []
        self.pairs = []
        self.records = []
    def add(self, n: int, s: str, o: str | None):
        self.mixed.append(n)
        self.mixed.append(s)
        self.optional.append(o)
        self.pairs.append((n,))
        self.pairs.append((n, s))
        self.records.append({"n": n, "s": s})
assert_type(Bag().mixed, list[Any])
assert_type(Bag().optional, list[Any])
assert_type(Bag().pairs, list[Any])
assert_type(Bag().records, list[Any])
"#,
);

testcase!(
    test_attribute_empty_container_from_calls_reading_it,
    r#"
from typing import Any, assert_type
class Bag:
    def __init__(self):
        self.items = []
        self.lengths = []
    def add(self):
        self.items.append(self.items)
        self.lengths.append(len(self.items))
assert_type(Bag().items, list[Any])
assert_type(Bag().lengths, list[int])
"#,
);

testcase!(
    test_call_site_return_type,
    r#"
from typing import assert_type
def i2(x):
    return x + 1
assert_type(i2(1), int)
assert_type(i2(1.5), float)

def first(xs, default=None):
    for x in xs:
        return x
    return default
assert_type(first([1]), int | None)

def scale(a, b=2):
    c = a * b
    if c > 10:
        return c
    return a
assert_type(scale(3), int)
assert_type(scale(3, b=1.5), float | int)

def pair(x, y: str):
    return (x, y)
assert_type(pair(1, "a"), tuple[int, str])

class Box:
    def get(self, x):
        return [x]
assert_type(Box().get("a"), list[str])
"#,
);

// Speculative checks of the body report no errors, and recursive functions keep their usual
// return type.
testcase!(
    test_call_site_return_type_limits,
    r#"
from typing import Any, assert_type
def bad(x):
    return x.missing
assert_type(bad(1), Any)

def deco(f):
    return f
@deco
def decorated(x):
    return x
assert_type(decorated(1), Any)
"#,
);

// A decorator factory that calls itself, directly and from a closure it returns, as django's
// `Library.filter` does. The decorated function is `Unknown`, as without call-site inference.
testcase!(
    test_call_site_return_type_recursive,
    r#"
from typing import Any, assert_type
class Library:
    def filter(self, name=None, filter_func=None):
        if name is None:
            def dec(func):
                return self.filter(func.__name__, func)
            return dec
        if callable(name) and filter_func is None:
            return self.filter(name.__name__, name)
        return filter_func
register = Library()
@register.filter
def cut(value, arg):
    return value
assert_type(cut, Any)
cut("abc", "b")
"#,
);

// A function that calls itself directly with the argument types of the outer call has the
// return type that repeated inference of its body settles on. A call with other argument types
// keeps the type inferred without argument types.
testcase!(
    test_call_site_return_type_direct_recursion,
    r#"
from typing import Any, assert_type
def fact(n):
    return 1 if n <= 1 else n * fact(n - 1)
assert_type(fact(3), int)
def wrap(x):
    if not x:
        return x
    return wrap([x])
assert_type(wrap(1), Any)
"#,
);

// A parameter whose attributes or items the body assigns is not inferred from the argument,
// because the argument's type does not describe the object after the call.
testcase!(
    test_call_site_return_type_mutated_parameter,
    r#"
from typing import Any, assert_type
def add_init(cls):
    def __init__(self, a=1):
        self.a = a
    cls.__init__ = __init__
    return cls
class C:
    pass
C2 = add_init(C)
assert_type(C2(a=2).a, Any)

def set_x(obj, n):
    obj.x = n
    return obj, n
assert_type(set_x(C(), 1), tuple[Any, int])

def fill(d, v):
    d["k"] = v
    return d
assert_type(fill({"a": "b"}, 1), Any)
"#,
);

// An unannotated class-body value is a default, and the values that methods assign add to its
// type. An annotated class-body value stays the declared type.
testcase!(
    test_class_body_default_joined_with_method_values,
    r#"
from typing import assert_type
class TextInput: ...
class Wrapper:
    def __init__(self, inner):
        self.inner = inner
class Field:
    widget = TextInput
    label = None
    def __init__(self, widget=None, label: str | None = None):
        widget = widget or self.widget
        if isinstance(widget, type):
            widget = widget()
        self.widget = widget
        self.label = label
def f(field: Field) -> None:
    field.widget = Wrapper(field.widget)
    assert_type(field.label, str | None)

class Annotated:
    count: int = 0
    def set(self):
        self.count = "a"  # E: `Literal['a']` is not assignable to attribute `count` with type `int`
"#,
);

// An unannotated method whose return union exceeds MAX_INFERRED_RETURN_UNION_WIDTH (3) widens to
// `Any` consistently both inside its defining module and when imported from another module.
fn cross_module_return_width_env() -> TestEnv {
    let mut env = TestEnv::one(
        "base",
        r#"
from typing import Any
def decode(u):
    return u.decode("utf-8")
class Base:
    def download(self, flag: bool, u: bytes | Any):
        if flag:
            return False
        return decode(u)
    def download_narrow(self, flag: bool):
        if flag:
            return False
        return "ok"
"#,
    );
    env.add(
        "sub",
        r#"
from typing import Any, Literal, assert_type
from base import Base
class Sub(Base):
    def extract_wide(self, flag: bool, u: bytes | Any, cond: bool):
        if cond:
            return self.download(flag, u)
    def extract_narrow(self, flag: bool, cond: bool):
        if cond:
            return self.download_narrow(flag)
assert_type(Sub().extract_wide(True, b"x", True), Any)
assert_type(Sub().extract_narrow(True, True), Literal[False, "ok"] | None)
"#,
    );
    env
}

testcase!(
    test_cross_module_inferred_return_consistency,
    cross_module_return_width_env(),
    r#"
from typing import Any, Literal, assert_type
from sub import Sub
assert_type(Sub().extract_wide(True, b"x", True), Any)
assert_type(Sub().extract_narrow(True, True), Literal[False, "ok"] | None)
"#,
);
