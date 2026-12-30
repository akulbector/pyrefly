// Counterparts of python/generics.py.
export {};

// probe: gen_lambda_infer
declare function apply<T, R>(f: (x: T) => R, x: T): R;

function gen_lambda_infer() {
  const r = apply((v) => v + 1, 1);
  type _1 = Assert<Equals<typeof r, number>>;
}

// probe: gen_join_args
declare function pick<T>(a: T, b: T): T;

function gen_join_args() {
  const r = pick(1, "a");
  type _1 = Assert<Equals<typeof r, number | string>>;
}

// probe: gen_union_unpack
declare function oneOf<Ts extends unknown[]>(...args: Ts): Ts[number];

function gen_union_unpack() {
  const r = oneOf(1, "a");
  type _1 = Assert<Equals<typeof r, number | string>>;
}

// probe: gen_compose
declare function compose<A, B, C>(f: (a: A) => B, g: (b: B) => C): (a: A) => C;

function gen_compose() {
  const h = compose((s: string) => s.length, String);
  const r = h("ab");
  type _1 = Assert<Equals<typeof r, string>>;
}

// probe: gen_reduce_empty_init
function gen_reduce_empty_init(xs: number[]) {
  const out = xs.reduce((acc, x) => acc.concat([x]), []);
  type _1 = Assert<Equals<typeof out, number[]>>;
}

// probe: gen_const_param
declare function ident<const T>(x: T): T;

function gen_const_param() {
  const r = ident(["a", 1]);
  type _1 = Assert<Equals<typeof r, readonly ["a", 1]>>;
}
