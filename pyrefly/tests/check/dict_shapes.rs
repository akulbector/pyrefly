/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! A dict literal whose keys are all string literals keeps a type for each key (an anonymous
//! TypedDict). These tests cover the places that type flows to, and the ordinary dict uses that
//! must keep working on it.

use crate::testcase;

testcase!(
    test_dict_literal_appended_to_empty_list,
    r#"
from typing import assert_type
def f(n: int, d: int):
    frags = []
    frags.append({"first": n, "flag": None if d else 1})
    assert_type(frags[0]["first"], int)
    assert_type(frags[0]["flag"], int | None)
"#,
);

testcase!(
    test_dict_literal_assigned_into_empty_dict,
    r#"
from typing import assert_type
def f(k: str, n: int):
    by_name = {}
    by_name[k] = {"id": n, "label": "x"}
    assert_type(by_name[k]["id"], int)
"#,
);

// After another use of the list, the values of a later literal are checked against the dict's
// value type, as for `dict[str, V]`, so a later literal may give a key another type the dict
// already holds.
testcase!(
    test_later_dict_literal_appended_to_list,
    r#"
def f(n: int):
    frags = []
    frags.append({"first": n, "flag": None})
    print(frags)
    frags.append({"first": n, "flag": n})
    frags.append({"first": n, "extra": n})
    frags.append({"first": "s"})  # E: `Literal['s']` is not assignable to dict value type `int | None`
"#,
);

testcase!(
    test_dict_literal_read_through_call_site_inference,
    r#"
from typing import assert_type
def read_info(n: int, d: int):
    frags = []
    frags.append({"first": n, "flag": None if d else 1})
    return frags
def first_frag(info):
    return info[0]["first"]
def missed(n: int, d: int):
    f = first_frag(read_info(n, d))
    assert_type(f, int)
    return f - (n + 1)
"#,
);

testcase!(
    test_dict_literals_in_list_literal,
    r#"
from typing import assert_type
rows = [{"id": 1, "name": "a"}, {"id": 2, "name": "b"}]
assert_type(rows[0]["id"], int)
assert_type(rows[0]["name"], str)
for row in rows:
    assert_type(row["id"], int)
"#,
);

testcase!(
    test_dict_literal_returned_from_unannotated_function,
    r#"
from typing import assert_type
def make(n: int, name: str):
    return {"id": n, "name": name, "parent": None}
def use():
    info = make(1, "a")
    assert_type(info["id"], int)
    assert_type(info["name"], str)
    assert_type(info["parent"], None)
"#,
);

testcase!(
    test_dict_literal_attribute_read_in_other_method,
    r#"
from typing import assert_type
class C:
    def __init__(self, n: int, name: str):
        self.info = {"id": n, "name": name}
    def get(self):
        assert_type(self.info["id"], int)
        return self.info["name"]
assert_type(C(1, "a").get(), str)
"#,
);

testcase!(
    test_dict_literals_joined_at_merge,
    r#"
from typing import assert_type
def f(c: bool):
    if c:
        d = {"a": 1}
    else:
        d = {"a": "x"}
    assert_type(d["a"], int | str)
"#,
);

testcase!(
    test_dict_literals_with_different_keys_joined,
    r#"
from typing import assert_type
def f(c: bool, n: int):
    if c:
        d = {"id": n, "name": "a"}
    else:
        d = {"id": n}
    assert_type(d["id"], int)
    assert_type(d["name"], str)
"#,
);

testcase!(
    test_dict_literal_passed_to_dict_parameters,
    r#"
from typing import Any, Mapping
def takes_object(d: dict[str, object]) -> None: ...
def takes_any(d: dict[str, Any]) -> None: ...
def takes_mapping(d: Mapping[str, object]) -> None: ...
def takes_values(d: dict[str, int | str]) -> None: ...
def f(n: int):
    d = {"id": n, "name": "a"}
    takes_object(d)
    takes_any(d)
    takes_mapping(d)
    takes_values(d)
    rows = [{"id": n, "name": "a"}]
    takes_object(rows[0])
    takes_values(rows[0])
"#,
);

// Python code treats a dict as an open mapping. A dict built from a literal accepts any write
// that `dict[str, V]` accepts, where `V` is the union of the literal's value types, and any value
// for a key that the literal does not name.
testcase!(
    test_dict_literal_used_as_open_mapping,
    r#"
import json
from typing import Literal, assert_type
def mutate(d: dict[str, int | None]) -> None:
    d["other"] = 1
def f(k: str, n: int):
    d = {"id": n, "parent": None}
    d["parent"] = 5
    assert_type(d["parent"], Literal[5])
    d["new_key"] = 1
    d.update({"more": 2})
    d.update(more=3)
    for key, value in d.items():
        assert_type(key, str)
        assert_type(value, int | None)
    for key in d:
        assert_type(key, str)
    json.dumps(d)
    mutate(d)
    del d[k]
    del d["id"]
    d["parent"] = "s"  # E: `Literal['s']` is not assignable to dict key `parent` with type `int | None`
    d["label"] = "s"
"#,
);

testcase!(
    test_dict_literal_in_list_used_as_open_mapping,
    r#"
def f(n: int):
    rows = [{"id": n, "parent": None}]
    rows[0]["parent"] = n
    rows[0]["new_key"] = n
    rows.append({"id": n, "parent": n})
"#,
);

// A list of dicts built from literals accepts the elements of another such list whenever
// `dict[str, V]` would, even if a key has a different type in each literal.
testcase!(
    test_dict_literal_list_extended_with_other_literals,
    r#"
def f(url: str, tbr, missing: None):
    formats = []
    formats.append({"url": url, "tbr": tbr})
    more = []
    more.append({"url": missing, "tbr": 1})
    formats.extend(more)
"#,
);

// A key that some joined literals do not name keeps the types of the literals that name it.
testcase!(
    test_key_missing_from_some_joined_literals,
    r#"
from typing import assert_type
def f(c: bool, n: int):
    if c:
        d = {"id": n, "name": "a", "tags": [n]}
    else:
        d = {"id": n, "tags": [n]}
    if "name" in d:
        d["name"].upper()
    for tag in d["tags"]:
        assert_type(tag, int)
"#,
);

// A key that no literal names may have been added by code that the checker does not follow,
// such as `update()`, so reading it gives `Unknown`.
testcase!(
    test_key_added_by_update,
    r#"
from typing import Any, assert_type
def get_kwargs(obj: object, prefix: str, post: bool):
    params = {"instance": obj, "prefix": prefix}
    if post:
        params.update({"data": {"a": "1"}, "save_as_new": True})
    return params
def create(obj: object, post: bool):
    p = get_kwargs(obj, "p", post)
    if p.get("save_as_new"):
        assert_type(p["data"], Any)
        p["data"] = p["data"].copy()
"#,
);

// A key that the literal does not name accepts any value, as when an empty dict is filled
// with a literal and then given more keys.
testcase!(
    test_key_missing_from_literal_accepts_any_value,
    r#"
from typing import Literal, assert_type
def f(rows: list[tuple[str, int]]):
    constraints = {}
    for name, unique in rows:
        if name not in constraints:
            constraints[name] = {"columns": [], "unique": bool(unique), "foreign_key": None}
        constraints[name]["columns"].append(name)
        constraints[name]["type"] = "btree"
    d = {"id": 1}
    d["label"] = "x"
    assert_type(d["label"], Literal["x"])
"#,
);

// A dict literal written into a container of dict literals may name keys that the earlier
// literals do not name, with values of any type, as when such a key is written directly.
testcase!(
    test_later_literal_with_other_keys,
    r#"
def f(n: int):
    by_name = {}
    by_name["a"] = {"x": n}
    by_name["b"] = {"y": "s"}
    by_name["c"] = {"x": "s"}  # E: `Literal['s']` is not assignable to dict value type `int`
    rows = []
    rows.append({"id": n})
    rows.append({"name": "a"})
"#,
);

// `update()` with a dict literal writes each of its keys, so a key that the dict's literal
// does not name accepts any value.
testcase!(
    test_update_with_new_keys,
    r#"
def f(post: bool, n: int):
    params = {"prefix": "p", "count": n}
    if post:
        params.update({"data": {"a": "1"}})
        params.update(extra=[n])
    params.update({"count": "s"})
    params.update({"count": [n]})  # E: `list[int]` is not assignable to dict key `count` with type `int | str`
"#,
);

// A key that no literal names may have been added with a value of any type, so reading it with
// `get`, `pop` or `setdefault` gives `Any`, as reading it with a subscript does.
testcase!(
    test_get_key_missing_from_literal,
    r#"
from typing import Any, assert_type
class Downloader:
    params = None
    def __init__(self, params: dict[str, Any]):
        self.params = {"nocheckcertificate": False}
        self.params.update(params)
        for hook in self.params.get("progress_hooks", []):
            print(hook)
def f():
    d = {"x": 1}
    assert_type(d.get("y"), Any | None)
    assert_type(d.pop("y"), Any)
    assert_type(d.setdefault("y", "s"), Any | str)
"#,
);

// A read of a key that no dict literal assigned to a local name names, and that the function
// never writes or tests with `in`, is an error when the dict never leaves the function's view.
// Any other use of the dict, such as a call that receives it or a method that can add keys,
// means that the key may exist.
testcase!(
    test_key_that_nothing_adds,
    r#"
from typing import Any
def fill(d: dict[str, Any]) -> None: ...
def f(other: dict[str, int]) -> None:
    cfg = {"host": "localhost", "port": 8080}
    print(cfg["prot"])  # E: Key `prot` is not in this dict, and the function never adds it
    print(cfg.get("host"))
    try:
        print(cfg["user"])
    except KeyError:
        pass
    seen = {"a": 1}
    seen["b"] = 2
    if "c" in seen:
        print(seen["c"])
    print(seen["b"])
    opened = {"a": 1}
    opened.update(other)
    print(opened["z"])
    passed = {"a": 1}
    fill(passed)
    print(passed["z"])
    captured = {"a": 1}
    def inner() -> None:
        print(captured["x"])
    print(captured["z"])
"#,
);
