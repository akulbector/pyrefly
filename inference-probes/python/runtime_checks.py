# Narrowing from runtime checks: `callable`, `hasattr`, `isinstance` and
# user-defined `TypeIs` functions.
from typing import assert_type, Callable, TypeIs


# probe: rt_callable_union
def rt_callable_union(g: int | Callable[[], int]) -> None:
    if callable(g):
        assert_type(g, Callable[[], int])  # ideal: () -> int
    else:
        assert_type(g, int)  # ideal: int


# probe: rt_callable_object
def rt_callable_object(o: object) -> None:
    if callable(o):
        o()  # ideal: no error


# probe: rt_hasattr_object
def rt_hasattr_object(o: object) -> None:
    if hasattr(o, "name"):
        print(o.name)  # ideal: no error


# probe: rt_isinstance_tuple
def rt_isinstance_tuple(x: int | str | None) -> None:
    if isinstance(x, (int, str)):
        assert_type(x, int | str)  # ideal: int | str
    else:
        assert_type(x, None)  # ideal: None


# probe: rt_isinstance_generic
def rt_isinstance_generic(x: list[int] | dict[str, int]) -> None:
    if isinstance(x, list):
        assert_type(x, list[int])  # ideal: list[int]
    else:
        assert_type(x, dict[str, int])  # ideal: dict[str, int]


# probe: rt_typeis_both
def is_str(x: object) -> TypeIs[str]:
    return isinstance(x, str)


def rt_typeis_both(v: int | str) -> None:
    if is_str(v):
        assert_type(v, str)  # ideal: str
    else:
        assert_type(v, int)  # ideal: int
