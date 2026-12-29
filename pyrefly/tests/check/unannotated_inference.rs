/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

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
