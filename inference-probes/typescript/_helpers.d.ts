// `Assert<Equals<A, B>>` fails to compile unless A and B are the same type.
// This is the TypeScript counterpart of Python's `assert_type`.
type Equals<A, B> =
  (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
type Assert<T extends true> = T;

// Uses a value, like Python's `print`.
declare function use(x: unknown): void;
