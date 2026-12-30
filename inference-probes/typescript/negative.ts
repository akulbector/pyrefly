// Counterparts of python/negative.py.
export {};

// probe: neg_literal_else
function neg_literal_else(x: "a" | "b" | "c") {
  if (x === "a") return;
  type _1 = Assert<Equals<typeof x, "b" | "c">>;
}

// probe: neg_in_tuple
function neg_in_tuple(x: "a" | "b" | "c") {
  if (["a", "b"].includes(x)) return;
  type _1 = Assert<Equals<typeof x, "c">>;
}

// probe: neg_bool_else
function neg_bool_else(flag: boolean) {
  if (flag) return;
  type _1 = Assert<Equals<typeof flag, false>>;
}

// probe: neg_none_or
function neg_none_or(x: number | null, y: string | null) {
  if (x === null || y === null) return;
  type _1 = Assert<Equals<typeof x, number>>;
  type _2 = Assert<Equals<typeof y, string>>;
}

// probe: neg_while_exit
interface Node {
  next: Node | null;
}

function neg_while_exit(node: Node | null) {
  while (node !== null) {
    node = node.next;
  }
  type _1 = Assert<Equals<typeof node, null>>;
}

// probe: neg_len_tuple
function neg_len_tuple(t: [number] | [number, string]) {
  if (t.length === 1) return;
  type _1 = Assert<Equals<typeof t, [number, string]>>;
}
