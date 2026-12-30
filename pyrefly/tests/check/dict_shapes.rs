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
    bug = "The list element widens to `dict[str, int | None]`",
    test_dict_literal_appended_to_empty_list,
    r#"
from typing import assert_type
def f(n: int, d: int):
    frags = []
    frags.append({"first": n, "flag": None if d else 1})
    assert_type(frags[0]["first"], int | None)
    assert_type(frags[0]["flag"], int | None)
"#,
);

testcase!(
    bug = "The dict value widens to `dict[str, int | str]`",
    test_dict_literal_assigned_into_empty_dict,
    r#"
from typing import assert_type
def f(k: str, n: int):
    by_name = {}
    by_name[k] = {"id": n, "label": "x"}
    assert_type(by_name[k]["id"], int | str)
"#,
);

// The values of a later literal are checked against the dict's value type, as for
// `dict[str, V]`, so a later literal may give a key another type the dict already holds.
testcase!(
    test_later_dict_literal_appended_to_list,
    r#"
def f(n: int):
    frags = []
    frags.append({"first": n, "flag": None})
    frags.append({"first": n, "flag": n})
    frags.append({"first": n, "extra": n})
    frags.append({"first": "s"})  # E: `Literal['s']` is not assignable to dict value type `int | None`
"#,
);

testcase!(
    bug = "The list element widens to `dict[str, int | None]`",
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
    assert_type(f, int | None)
    return f - (n + 1)  # E: `-` is not supported between `None` and `int`
"#,
);

testcase!(
    bug = "The list element widens to `dict[str, int | str]`",
    test_dict_literals_in_list_literal,
    r#"
from typing import assert_type
rows = [{"id": 1, "name": "a"}, {"id": 2, "name": "b"}]
assert_type(rows[0]["id"], int | str)
assert_type(rows[0]["name"], int | str)
for row in rows:
    assert_type(row["id"], int | str)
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

// A key that only one of the joined literals has may hold any value of the other literal,
// because a dict literal does not stop other keys from being added later.
testcase!(
    bug = "The join widens to `dict[str, int | str]`",
    test_dict_literals_with_different_keys_joined,
    r#"
from typing import assert_type
def f(c: bool, n: int):
    d = {"id": n, "name": "a"} if c else {"id": n}
    assert_type(d["id"], int | str)
    assert_type(d["name"], str | int)
"#,
);

testcase!(
    bug = "A dict literal's type is invariant in its value type",
    test_dict_literal_passed_to_dict_parameters,
    r#"
from typing import Any, Mapping
def takes_object(d: dict[str, object]) -> None: ...
def takes_any(d: dict[str, Any]) -> None: ...
def takes_mapping(d: Mapping[str, object]) -> None: ...
def takes_values(d: dict[str, int | str]) -> None: ...
def f(n: int):
    d = {"id": n, "name": "a"}
    takes_object(d)  # E: Argument `dict[str, int | str]` is not assignable to parameter `d` with type `dict[str, object]`
    takes_any(d)
    takes_mapping(d)
    takes_values(d)
    rows = [{"id": n, "name": "a"}]
    takes_object(rows[0])  # E: Argument `dict[str, int | str]` is not assignable to parameter `d` with type `dict[str, object]`
    takes_values(rows[0])
"#,
);

// Python code treats a dict as an open mapping. A dict built from a literal accepts any write
// that `dict[str, V]` accepts, where `V` is the union of the literal's value types.
testcase!(
    bug = "A write is checked against the key's type in the literal",
    test_dict_literal_used_as_open_mapping,
    r#"
import json
from typing import assert_type
def mutate(d: dict[str, int | None]) -> None:
    d["other"] = 1
def f(k: str, n: int):
    d = {"id": n, "parent": None}
    d["parent"] = 5  # E: `Literal[5]` is not assignable to dict key `parent` with type `None`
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
    d["bad"] = "s"  # E: `Literal['s']` is not assignable to dict key `bad` with type `int | None`
"#,
);

testcase!(
    bug = "A write is checked against the key's type in the literal",
    test_dict_literal_in_list_used_as_open_mapping,
    r#"
def f(n: int):
    rows = [{"id": n, "parent": None}]
    rows[0]["parent"] = n  # E: `int` is not assignable to dict key `parent` with type `None`
    rows[0]["new_key"] = n
    rows.append({"id": n, "parent": n})
"#,
);
