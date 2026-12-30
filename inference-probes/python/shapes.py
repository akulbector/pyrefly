# Dict and list shapes: dict literals keep a type for each key, through
# variables, function returns, lists and branches.
from typing import assert_type


# probe: shape_dict_key
def shape_dict_key() -> None:
    cfg = {"host": "localhost", "port": 8080}
    assert_type(cfg["port"], int)  # ideal: int
    assert_type(cfg["host"], str)  # ideal: str


# probe: shape_dict_from_func
def make_cfg():
    return {"host": "localhost", "port": 8080}


def shape_dict_from_func() -> None:
    assert_type(make_cfg()["port"], int)  # ideal: int


# probe: shape_dict_append
def shape_dict_append() -> None:
    rows = []
    rows.append({"id": 1, "name": "a"})
    assert_type(rows[0]["id"], int)  # ideal: int


# probe: shape_dict_join
def shape_dict_join(flag: bool) -> None:
    if flag:
        d = {"id": 1}
    else:
        d = {"id": 2, "name": "b"}
    assert_type(d["id"], int)  # ideal: int


# probe: shape_misspelled_key
def shape_misspelled_key() -> None:
    cfg = {"host": "localhost", "port": 8080}
    # ideal: an error, because no dict literal assigned to `cfg` has this key.
    print(cfg["prot"])  # expect-error


# probe: shape_list_in_dict
def shape_list_in_dict() -> None:
    data = {"items": [1, 2], "name": "x"}
    data["items"].append(3)  # ideal: no error


# probe: shape_two_literals
def shape_two_literals() -> None:
    by_name = {}
    by_name["a"] = {"x": 1}
    by_name["b"] = {"y": "s"}  # ideal: no error


# probe: shape_update_later
def shape_update_later(post: bool) -> None:
    params = {"prefix": "p", "count": 1}
    if post:
        params.update({"data": {"a": "1"}})
    if "data" in params:
        params["data"] = params["data"].copy()  # ideal: no error
