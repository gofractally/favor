// The names in tests/pside.json resolve to the checkout's own test support.
declare module "node:test" {
    export function test(name: string, run: () => void | Promise<void>): void;
    export function afterEach(run: () => void | Promise<void>): void;
}
declare module "node:assert/strict" {
    interface Assertions {
        ok(value: unknown, message?: string): asserts value;
        equal(actual: unknown, expected: unknown, message?: string): void;
        deepEqual(actual: unknown, expected: unknown, message?: string): void;
        match(text: string, pattern: RegExp, message?: string): void;
        doesNotMatch(text: string, pattern: RegExp, message?: string): void;
        throws(run: () => unknown, pattern?: RegExp): void;
        rejects(result: Promise<unknown>, pattern?: RegExp): Promise<void>;
    }
    const assert: Assertions;
    export default assert;
}
declare module "*web-spec.mjs" {
    export function file(name: string): void;
    export const assert: typeof import("node:assert/strict").default;
    export const test: typeof import("node:test").test;
}
declare module "react-dom/server" {
    export function renderToStaticMarkup(node: import("react").ReactNode): string;
}
