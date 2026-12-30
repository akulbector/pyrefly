// Counterparts of python/correlated.py.
export {};

// probe: corr_conditional_expr
function corr_conditional_expr(x: number | null) {
  const y = x === null ? null : String(x);
  if (y !== null) {
    type _1 = Assert<Equals<typeof x, number>>;
  }
}

// probe: corr_branch_assign
function corr_branch_assign(flag: boolean, n: number, s: string) {
  let a, b;
  if (flag) {
    [a, b] = [n, s];
  } else {
    [a, b] = [null, null];
  }
  if (a !== null) {
    type _1 = Assert<Equals<typeof b, string>>;
  }
}

// probe: corr_stored_condition
function corr_stored_condition(x: number | null) {
  const ok = x !== null;
  if (ok) {
    type _1 = Assert<Equals<typeof x, number>>;
  }
}

// probe: corr_stored_and
function corr_stored_and(h: string): number {
  let start: number | null = null;
  let end: number | null = null;
  const m = /(\d+)-(\d+)/.exec(h);
  if (m) {
    start = Number(m[1]);
    end = Number(m[2]);
  }
  const ok = start !== null && end !== null;
  return ok ? end - start + 1 : 0;
}

// probe: corr_derived_op
function corr_derived_op(flag: boolean, n: number, m: number, s: string, t: string) {
  let a, b;
  if (flag) {
    [a, b] = [n, m];
  } else {
    [a, b] = [s, t];
  }
  const c = a + b;
  type _1 = Assert<Equals<typeof c, number | string>>;
}

// probe: corr_loop_flag
function corr_loop_flag(items: number[]) {
  let found = false;
  let hit = null;
  for (const item of items) {
    if (item > 0) {
      found = true;
      hit = item;
      break;
    }
  }
  if (found) {
    type _1 = Assert<Equals<typeof hit, number>>;
  }
}
