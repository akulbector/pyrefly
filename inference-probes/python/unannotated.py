# Unannotated code: return types, types inferred from call sites and
# defaults, and attribute types from every method that assigns them.
from typing import assert_type, Literal


# probe: unann_return_literal
def ret():
    return 1


def unann_return_literal() -> None:
    assert_type(ret(), Literal[1])  # ideal: Literal[1]


# probe: unann_callsite
def inc(v):
    return v + 1


def unann_callsite(n: int, x: float) -> None:
    assert_type(inc(n), int)  # ideal: int
    assert_type(inc(x), float)  # ideal: float


# probe: unann_param_default
def scale(x, factor=2):
    return x * factor


def unann_param_default(n: int) -> None:
    assert_type(scale(n), int)  # ideal: int


# probe: unann_recursive
def fact(n):
    return 1 if n <= 1 else n * fact(n - 1)


def unann_recursive(n: int) -> None:
    assert_type(fact(n), int)  # ideal: int


# probe: unann_attr_methods
class Conn:
    def __init__(self):
        self.port = None

    def open(self):
        self.port = 8080


def unann_attr_methods() -> None:
    assert_type(Conn().port, int | None)  # ideal: int | None


# probe: unann_attr_list_append
class Bag:
    def __init__(self):
        self.items = []

    def add(self, v: int):
        self.items.append(v)


def unann_attr_list_append() -> None:
    assert_type(Bag().items, list[int])  # ideal: list[int]


# probe: unann_override_stub
def lookup(url):
    return {"id": url}


class Extractor:
    def extract(self, url):
        pass


class SiteExtractor(Extractor):
    # ideal: no error; the base method is an unannotated stub.
    def extract(self, url):
        return lookup(url)
