// Counterparts of python/shapes.py: Python dict literals map to object
// literals. TypeScript has no `dict.update`, so shape_update_later is n/a.
export {};

// probe: shape_dict_key
function shape_dict_key() {
  const cfg = { host: "localhost", port: 8080 };
  type _1 = Assert<Equals<typeof cfg["port"], number>>;
  type _2 = Assert<Equals<typeof cfg["host"], string>>;
}

// probe: shape_dict_from_func
function makeCfg() {
  return { host: "localhost", port: 8080 };
}

function shape_dict_from_func() {
  const port = makeCfg()["port"];
  type _1 = Assert<Equals<typeof port, number>>;
}

// probe: shape_dict_append
function shape_dict_append() {
  const rows = [];
  rows.push({ id: 1, name: "a" });
  const id = rows[0]["id"];
  type _1 = Assert<Equals<typeof id, number>>;
}

// probe: shape_dict_join
function shape_dict_join(flag: boolean) {
  let d;
  if (flag) {
    d = { id: 1 };
  } else {
    d = { id: 2, name: "b" };
  }
  const id = d["id"];
  type _1 = Assert<Equals<typeof id, number>>;
}

// probe: shape_misspelled_key
function shape_misspelled_key() {
  const cfg = { host: "localhost", port: 8080 };
  // @ts-expect-error
  use(cfg["prot"]);
}

// probe: shape_list_in_dict
function shape_list_in_dict() {
  const data = { items: [1, 2], name: "x" };
  data["items"].push(3);
}

// probe: shape_two_literals
function shape_two_literals() {
  const byName = {};
  byName["a"] = { x: 1 };
  byName["b"] = { y: "s" };
}
