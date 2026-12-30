// Counterparts of python/discriminated.py. Python dataclasses and TypedDicts
// both map to object types here.
export {};

type Ok = { kind: "ok"; value: number };
type Err = { kind: "err"; message: string };
type Circle = { shape: "circle"; radius: number };
type Square = { shape: "square"; side: number };
type Pair = ["ok", number] | ["err", string];

// probe: disc_field
function disc_field(r: Ok | Err) {
  if (r.kind === "ok") {
    type _1 = Assert<Equals<typeof r, Ok>>;
  } else {
    type _2 = Assert<Equals<typeof r, Err>>;
  }
}

// probe: disc_typeddict_tag
function disc_typeddict_tag(s: Circle | Square) {
  if (s["shape"] === "circle") {
    type _1 = Assert<Equals<typeof s, Circle>>;
  } else {
    type _2 = Assert<Equals<typeof s, Square>>;
  }
}

// probe: disc_typeddict_in
function disc_typeddict_in(s: Circle | Square) {
  if ("radius" in s) {
    type _1 = Assert<Equals<typeof s, Circle>>;
  }
}

// probe: disc_tuple_index
function disc_tuple_index(p: Pair) {
  if (p[0] === "ok") {
    type _1 = Assert<Equals<typeof p, ["ok", number]>>;
  }
}

// probe: disc_destructured
function disc_destructured(p: Pair) {
  const [kind, payload] = p;
  if (kind === "ok") {
    type _1 = Assert<Equals<typeof payload, number>>;
  } else {
    type _2 = Assert<Equals<typeof payload, string>>;
  }
}

// probe: disc_destructured_reverse
function disc_destructured_reverse(p: Pair) {
  const [kind, payload] = p;
  if (typeof payload === "number") {
    type _1 = Assert<Equals<typeof kind, "ok">>;
  }
}

// probe: disc_destructured_bool
function disc_destructured_bool(r: [true, number] | [false, string]) {
  const [ok, value] = r;
  if (ok) {
    type _1 = Assert<Equals<typeof value, number>>;
  }
}

// probe: disc_nested_unpack
function disc_nested_unpack(
  p: ["point", [number, number]] | ["name", [string, string]],
) {
  const [kind, [first]] = p;
  if (kind === "point") {
    type _1 = Assert<Equals<typeof first, number>>;
  }
}
