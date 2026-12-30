# Generics and literal preservation: solving type variables from arguments,
# lambdas and variadic tuples, and keeping literal types when asked to.
from functools import reduce
from typing import assert_type, Callable, Literal, Union


# probe: gen_lambda_infer
def apply[T, R](f: Callable[[T], R], x: T) -> R:
    return f(x)


def gen_lambda_infer() -> None:
    assert_type(apply(lambda v: v + 1, 1), int)  # ideal: int


# probe: gen_join_args
def pick[T](a: T, b: T) -> T:
    return a


def gen_join_args() -> None:
    assert_type(pick(1, "a"), int | str)  # ideal: int | str


# probe: gen_union_unpack
def one_of[*Ts](*args: *Ts) -> Union[*Ts]:
    raise NotImplementedError


def gen_union_unpack() -> None:
    assert_type(one_of(1, "a"), int | str)  # ideal: int | str


# probe: gen_compose
def compose[A, B, C](f: Callable[[A], B], g: Callable[[B], C]) -> Callable[[A], C]:
    return lambda x: g(f(x))


def gen_compose() -> None:
    h = compose(len, str)
    assert_type(h("ab"), str)  # ideal: str


# probe: gen_reduce_empty_init
def gen_reduce_empty_init(xs: list[int]) -> None:
    # ideal: no error, and the result is `list[int]`.
    out = reduce(lambda acc, x: acc + [x], xs, [])
    assert_type(out, list[int])


# probe: gen_const_param
# `Const` is the fork's opt-in marker for type parameters that keep literal
# types, like TypeScript's `<const T>`. Other checkers lack the feature.
from pyrefly_extensions import Const


def ident[T: Const](x: T) -> T:
    return x


def gen_const_param() -> None:
    # ideal: tuple[Literal["a"], Literal[1]]
    assert_type(ident(("a", 1)), tuple[Literal["a"], Literal[1]])
