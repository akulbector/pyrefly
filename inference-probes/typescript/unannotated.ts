// Counterparts of python/unannotated.py. Under `--strict`, TypeScript requires
// annotations on parameters, so the call-site probes fail by design. A
// TypeScript class must declare its fields, so the attribute probes are n/a.
export {};

// probe: unann_return_literal
function ret() {
  return 1;
}

function unann_return_literal() {
  const r = ret();
  type _1 = Assert<Equals<typeof r, 1>>;
}

// probe: unann_callsite
function inc(v) {
  return v + 1;
}

function unann_callsite(n: number) {
  const r = inc(n);
  type _1 = Assert<Equals<typeof r, number>>;
}

// probe: unann_param_default
function scale(x, factor = 2) {
  return x * factor;
}

function unann_param_default(n: number) {
  const r = scale(n);
  type _1 = Assert<Equals<typeof r, number>>;
}

// probe: unann_recursive
function fact(n) {
  return n <= 1 ? 1 : n * fact(n - 1);
}

function unann_recursive(n: number) {
  const r = fact(n);
  type _1 = Assert<Equals<typeof r, number>>;
}

// probe: unann_override_stub
function lookup(url) {
  return { id: url };
}

class Extractor {
  extract(url) {}
}

class SiteExtractor extends Extractor {
  extract(url) {
    return lookup(url);
  }
}
