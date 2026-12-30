# Discriminated unions: a test on a tag narrows the value that carries it,
# whether the tag is a field, a TypedDict key, or a tuple element.
from dataclasses import dataclass
from typing import assert_type, final, Literal, TypedDict


@dataclass
class Ok:
    kind: Literal["ok"]
    value: int


@dataclass
class Err:
    kind: Literal["err"]
    message: str


@final
class Circle(TypedDict):
    shape: Literal["circle"]
    radius: float


@final
class Square(TypedDict):
    shape: Literal["square"]
    side: float


Pair = tuple[Literal["ok"], int] | tuple[Literal["err"], str]


# probe: disc_field
def disc_field(r: Ok | Err) -> None:
    if r.kind == "ok":
        assert_type(r, Ok)  # ideal: Ok
    else:
        assert_type(r, Err)  # ideal: Err


# probe: disc_typeddict_tag
def disc_typeddict_tag(s: Circle | Square) -> None:
    if s["shape"] == "circle":
        assert_type(s, Circle)  # ideal: Circle
    else:
        assert_type(s, Square)  # ideal: Square


# probe: disc_typeddict_in
def disc_typeddict_in(s: Circle | Square) -> None:
    # Both TypedDicts are final, so only a `Circle` has a "radius" key.
    if "radius" in s:
        assert_type(s, Circle)  # ideal: Circle


# probe: disc_tuple_index
def disc_tuple_index(p: Pair) -> None:
    if p[0] == "ok":
        assert_type(p, tuple[Literal["ok"], int])  # ideal: tuple[Literal["ok"], int]


# probe: disc_destructured
def disc_destructured(p: Pair) -> None:
    kind, payload = p
    if kind == "ok":
        assert_type(payload, int)  # ideal: int
    else:
        assert_type(payload, str)  # ideal: str


# probe: disc_destructured_reverse
def disc_destructured_reverse(p: Pair) -> None:
    kind, payload = p
    if isinstance(payload, int):
        assert_type(kind, Literal["ok"])  # ideal: Literal["ok"]


# probe: disc_destructured_bool
def disc_destructured_bool(
    r: tuple[Literal[True], int] | tuple[Literal[False], str],
) -> None:
    ok, value = r
    if ok:
        assert_type(value, int)  # ideal: int


# probe: disc_nested_unpack
def disc_nested_unpack(
    p: tuple[Literal["point"], tuple[int, int]]
    | tuple[Literal["name"], tuple[str, str]],
) -> None:
    kind, (first, _) = p
    if kind == "point":
        assert_type(first, int)  # ideal: int
