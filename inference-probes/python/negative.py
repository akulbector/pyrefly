# Narrowing in negative branches: what an `else` branch or the code after an
# early `return` knows because a test was false.
from dataclasses import dataclass
from typing import assert_type, Literal


# probe: neg_literal_else
def neg_literal_else(x: Literal["a", "b", "c"]) -> None:
    if x == "a":
        return
    assert_type(x, Literal["b", "c"])  # ideal: Literal["b", "c"]


# probe: neg_in_tuple
def neg_in_tuple(x: Literal["a", "b", "c"]) -> None:
    if x in ("a", "b"):
        return
    assert_type(x, Literal["c"])  # ideal: Literal["c"]


# probe: neg_bool_else
def neg_bool_else(flag: bool) -> None:
    if flag:
        return
    assert_type(flag, Literal[False])  # ideal: Literal[False]


# probe: neg_none_or
def neg_none_or(x: int | None, y: str | None) -> None:
    if x is None or y is None:
        return
    assert_type(x, int)  # ideal: int
    assert_type(y, str)  # ideal: str


# probe: neg_while_exit
@dataclass
class Node:
    next: "Node | None"


def neg_while_exit(node: Node | None) -> None:
    while node is not None:
        node = node.next
    assert_type(node, None)  # ideal: None


# probe: neg_len_tuple
def neg_len_tuple(t: tuple[int] | tuple[int, str]) -> None:
    if len(t) == 1:
        return
    assert_type(t, tuple[int, str])  # ideal: tuple[int, str]
