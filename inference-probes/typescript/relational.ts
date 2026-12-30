// Counterparts of python/relational.py.
export {};

// probe: rel_and_else
function rel_and_else(a: boolean, b: boolean) {
  if (a && b) {
  } else {
    if (a) {
      type _1 = Assert<Equals<typeof b, false>>;
    }
  }
}

// probe: rel_and_early_return
function rel_and_early_return(a: boolean, b: boolean) {
  if (a && b) return;
  if (a) {
    type _1 = Assert<Equals<typeof b, false>>;
  }
}

// probe: rel_or_then_not
function rel_or_then_not(a: boolean, b: boolean) {
  if (a || b) {
    if (!a) {
      type _1 = Assert<Equals<typeof b, true>>;
    }
  }
}

// probe: rel_none_pair
function rel_none_pair(x: number | null, y: number | null) {
  if (x === null && y === null) return;
  if (x === null) {
    type _1 = Assert<Equals<typeof y, number>>;
  }
}

// probe: rel_elif
function rel_elif(x: number | null, y: string | null) {
  if (x === null && y === null) {
  } else if (x === null) {
    type _1 = Assert<Equals<typeof y, string>>;
  }
}

// probe: rel_isinstance_pair
function rel_isinstance_pair(x: number | string, y: number | string) {
  if (typeof x === "number" && typeof y === "number") return;
  if (typeof x === "number") {
    type _1 = Assert<Equals<typeof y, string>>;
  }
}
