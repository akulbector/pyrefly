// Counterparts of python/runtime_checks.py: `typeof x === "function"` for
// `callable`, `in` for `hasattr`, `typeof` and `Array.isArray` for
// `isinstance`, and type predicates for `TypeIs`.
export {};

// probe: rt_callable_union
function rt_callable_union(g: number | (() => number)) {
  if (typeof g === "function") {
    type _1 = Assert<Equals<typeof g, () => number>>;
  } else {
    type _2 = Assert<Equals<typeof g, number>>;
  }
}

// probe: rt_callable_object
function rt_callable_object(o: object) {
  if (typeof o === "function") {
    o();
  }
}

// probe: rt_hasattr_object
function rt_hasattr_object(o: object) {
  if ("name" in o) {
    use(o.name);
  }
}

// probe: rt_isinstance_tuple
function rt_isinstance_tuple(x: number | string | null) {
  if (typeof x === "number" || typeof x === "string") {
    type _1 = Assert<Equals<typeof x, number | string>>;
  } else {
    type _2 = Assert<Equals<typeof x, null>>;
  }
}

// probe: rt_isinstance_generic
function rt_isinstance_generic(x: number[] | Record<string, number>) {
  if (Array.isArray(x)) {
    type _1 = Assert<Equals<typeof x, number[]>>;
  } else {
    type _2 = Assert<Equals<typeof x, Record<string, number>>>;
  }
}

// probe: rt_typeis_both
function isStr(x: unknown): x is string {
  return typeof x === "string";
}

function rt_typeis_both(v: number | string) {
  if (isStr(v)) {
    type _1 = Assert<Equals<typeof v, string>>;
  } else {
    type _2 = Assert<Equals<typeof v, number>>;
  }
}
