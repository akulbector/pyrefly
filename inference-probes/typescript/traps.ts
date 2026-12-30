// Counterparts of python/traps.py. TypeScript has no `__eq__` overrides, no
// `type(x) is C`, and no date subclasses, so those probes are n/a. A numeric
// enum stands in for `Flag`: any number is a valid value of it.
export {};

// probe: trap_flag_enum
enum Perm {
  R = 1,
  W = 2,
}

function trap_flag_enum(p: Perm) {
  if (p === Perm.R) return;
  if (p === Perm.W) return;
  // `Perm.R | Perm.W` is 3, so `p` is still a `Perm`.
  type _1 = Assert<Equals<typeof p, Perm>>;
}

// probe: trap_append_mixed
function trap_append_mixed() {
  const items = [];
  items.push(1);
  items.push("a");
}

// probe: trap_loop_prev
function trap_loop_prev(xs: number[]) {
  let first = true;
  let prev: number;
  for (const x of xs) {
    if (first) {
      prev = x;
      first = false;
    } else {
      use(prev + x);
    }
  }
}

// probe: trap_literal_attr
type Shape = "crop" | "visible";

class Render {
  mode: Shape;
  constructor(mode: Shape) {
    this.mode = mode;
  }
}

class Live {
  mode;
  render;
  constructor(mode: Shape = "crop") {
    this.mode = mode;
    this.render = new Render(mode);
  }
  stop() {
    this.mode = "visible";
    this.render.mode = this.mode;
  }
}

// probe: trap_class_default
class TextInput {}

class Wrapper {
  inner;
  constructor(inner) {
    this.inner = inner;
  }
}

class Field {
  widget = TextInput;
  constructor(widget = null) {
    widget = widget || this.widget;
    if (typeof widget === "function") {
      widget = new widget();
    }
    this.widget = widget;
  }
}

function trap_class_default(f: Field) {
  f.widget = new Wrapper(f.widget);
}
