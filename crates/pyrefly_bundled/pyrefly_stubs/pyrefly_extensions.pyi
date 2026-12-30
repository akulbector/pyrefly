"""Typing constructs that only Pyrefly understands.

This module exists only for type checking. Import it under `typing.TYPE_CHECKING`, and use it in
annotations that are not evaluated at run time.
"""

from typing import Generic, TypeVar, _SpecialForm

_B = TypeVar("_B")

# `typeof[x]` is the type that Pyrefly infers for `x` where the annotation appears, or the
# declared type of `x` if it has an annotation. `x` is a name or a dotted name of a module or
# class attribute.
#
#     cfg = {"debug": True, "level": 3}
#     def load(d: typeof[cfg]) -> None: ...  # `d` is `dict[str, bool | int]`
typeof: _SpecialForm

class Const(Generic[_B]):
    """
    A bound that makes a type parameter keep the literal types of its arguments.

    `def ident[T: Const](x: T) -> T` gives `ident((1, "b"))` the type
    `tuple[Literal[1], Literal["b"]]`. `Const[B]` keeps the bound `B`.
    """
