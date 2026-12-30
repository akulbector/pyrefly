// Counterparts of python/enums.py. TypeScript enums have no `.value`, and an
// enum cannot be called to look up a member, so those probes are n/a.
export {};

enum Color {
  R = 1,
  G = 2,
  B = 3,
}

enum Mode {
  READ = "r",
  WRITE = "w",
}

// probe: enum_eq_or_is
function enum_eq_or_is(c: Color) {
  if (c === Color.R || c === Color.G) return;
  type _1 = Assert<Equals<typeof c, Color.B>>;
}

// probe: enum_in_tuple
function enum_in_tuple(c: Color) {
  if ([Color.R, Color.G].includes(c)) return;
  type _1 = Assert<Equals<typeof c, Color.B>>;
}

// probe: enum_strenum_raw_eq
function enum_strenum_raw_eq(m: Mode) {
  if (m === "r") return;
  type _1 = Assert<Equals<typeof m, Mode.WRITE>>;
}

// probe: enum_member_as_literal
function enum_member_as_literal() {
  const x: "r" = Mode.READ;
}

// probe: enum_exhaustive_return
function enum_exhaustive_return(c: Color): number {
  if (c === Color.R) {
    return 1;
  } else if (c === Color.G) {
    return 2;
  } else if (c === Color.B) {
    return 3;
  }
}
