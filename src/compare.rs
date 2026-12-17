//! The rules a later checkout is held to: whether it still offers what a
//! release record had (docs/dev/compatibility.md in NSH). NSH's tools
//! share them, so the comparison is NSH's own (`nsh_js::surface`); these
//! tests hold the rules as this repository relies on them, so a change of
//! them in NSH fails here too.

use nsh_js::surface::{closed, compatible, declarations, erase_names, is_closed, runtime, types};

#[test]
fn widening_is_compatible() {
    assert!(compatible("a?: \"x\" | \"y\"", "a?: \"x\" | \"y\" | \"z\""));
    assert!(!compatible("a?: \"x\" | \"y\"", "a?: \"x\""));
    assert!(compatible(
        "type OS = \"ios\" | \"android\"",
        "type OS = \"ios\" | \"android\" | \"web\""
    ));
    assert!(compatible(
        "export declare function f(a: number): void",
        "export declare function f(a: number, b?: string): void"
    ));
    assert!(compatible(
        "export declare function f(a: number): void",
        "export declare function f(a?: number): void"
    ));
    assert!(compatible(
        "m(a: X): void",
        "m(a: X | Y, ...rest: Z[]): void"
    ));
    assert!(!compatible(
        "export declare function f(a: number): void",
        "export declare function f(a: number, b: string): void"
    ));
    assert!(!compatible("m(a: X): number", "m(a: X): string"));
    assert!(!compatible("m(a: X | Y): void", "m(a: X): void"));
    // Names are not types; a void result may become a value, but not a
    // callback's (the app's to return).
    assert!(compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index: number) => void"
    ));
    assert!(compatible("dismiss(): void", "dismiss(): Promise<void>"));
    assert!(compatible("m(a: X): void", "m(b: X): Promise<void>"));
    assert!(compatible(
        "export declare const S: ((p: P) => E) & { a(x: string): void; b(): void }",
        "export declare const S: ((props: P) => E) & { a(text: string): Promise<void>; b(): void }"
    ));
    assert!(!compatible(
        "onPress?: () => void",
        "onPress?: () => Promise<void>"
    ));
    assert!(!compatible("m(): number", "m(): Promise<number>"));
    // A callback's parameters are the app's to accept.
    assert!(!compatible(
        "onPress?: (e: X) => void",
        "onPress?: (e: X | Y) => void"
    ));
    assert!(compatible(
        "onPress?: ((e: X) => void) | null",
        "onPress?: ((e: X) => void) | null | string"
    ));
}

/// Whether the `Pick` alias `old` → `new` holds, beside the interfaces
/// `decls`.
fn pick_widened(old: &str, new: &str, decls: &str) -> bool {
    let file = |pick: &str| [("t.d.ts".to_owned(), format!("{decls}\n{pick};"))];
    types(&file(old), &file(new)).is_empty()
}

#[test]
fn picks_gain_optional_keys_only() {
    let decls = "export interface Base { a?: string; b: number }\n\
                 export interface Props extends Base { c?: boolean }";
    let old = "export type P = Pick<Props, \"a\">";
    // Optional, in the interface or a base.
    assert!(pick_widened(
        old,
        "export type P = Pick<Props, \"a\" | \"c\">",
        decls
    ));
    // Required: an app's object lacks it.
    assert!(!pick_widened(
        old,
        "export type P = Pick<Props, \"a\" | \"b\">",
        decls
    ));
    // Unknown, another base, a key gone.
    assert!(!pick_widened(
        old,
        "export type P = Pick<Props, \"a\" | \"z\">",
        decls
    ));
    assert!(!pick_widened(
        old,
        "export type P = Pick<Base, \"a\">",
        decls
    ));
    assert!(!pick_widened(
        "export type P = Pick<Props, \"a\" | \"c\">",
        "export type P = Pick<Props, \"a\">",
        decls
    ));
    let breaks = types(
        &[("t.d.ts".into(), "export interface Props { a?: string; c?: boolean }\nexport type P = Pick<Props, \"a\">;".into())],
        &[("t.d.ts".into(), "export interface Props { a?: string; c?: boolean }\nexport type P = Pick<Props, \"a\" | \"c\">;".into())],
    );
    assert!(breaks.is_empty(), "{breaks:?}");
}

#[test]
fn parameter_names_are_not_compared() {
    // A callback's or event handler's parameter renamed.
    assert!(compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index: number) => void"
    ));
    // A method's, a function's and a nested callback's.
    assert!(compatible("m(a: X, b?: Y): void", "m(x: X, y?: Y): void"));
    assert!(compatible(
        "export declare function f(a: number, ...rest: string[]): void",
        "export declare function f(n: number, ...more: string[]): void"
    ));
    assert!(compatible(
        "subscribe(on: (a: number, b: string) => void): () => void",
        "subscribe(listener: (count: number, label: string) => void): () => void"
    ));
    // Renamed and widened at once.
    assert!(compatible("m(a: X): void", "m(b: X | Y, c?: Z): void"));
    assert!(compatible("m(a: X): void", "m(b?: X): void"));
    assert!(compatible(
        "export declare const S: ((props: P) => JSX.Element) & { set(a: number): void; }",
        "export declare const S: ((p: P) => JSX.Element) & { set(value: number): void; }"
    ));
    // Strings and property names are not parameters.
    assert_eq!(
        erase_names("f(e: { x: number }, s: \"(a: b) => c\"): void"),
        "f(_: { x: number }, _: \"(a: b) => c\"): void"
    );
    assert_eq!(
        erase_names("m(this: Foo, a?: (A | B)[]): (C)"),
        "m(this: Foo, _?: (A | B)[]): (C)"
    );
}

#[test]
fn default_exports_are_compared() {
    let old = declarations("declare const value: number; export default value;");
    assert_eq!(old["default"].kind, "re-export");
    let base = vec![("example.d.ts".into(), "export default value;".into())];
    assert!(types(&base, &base).is_empty());
    assert!(!types(&base, &[("example.d.ts".into(), String::new())]).is_empty());
    assert!(
        !types(
            &base,
            &[("example.d.ts".into(), "export default other;".into())]
        )
        .is_empty()
    );
    assert_ne!(
        old["default"].members,
        declarations("export default other;")["default"].members
    );
}

#[test]
fn real_changes_still_break_with_names_erased() {
    // A type, a count, an optionality, a return type.
    assert!(!compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index: string) => void"
    ));
    assert!(!compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index: number, more: number) => void"
    ));
    assert!(!compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index?: number) => void"
    ));
    assert!(!compatible(
        "onSelect?: (data: number) => void",
        "onSelect?: (index: number) => boolean"
    ));
    assert!(!compatible("m(a?: X): void", "m(b: X): void"));
    assert!(!compatible("m(a: X): void", "m(b: X, c: Y): void"));
    assert!(!compatible(
        "m(cb: (a: X) => void): void",
        "m(listener: (value: Y) => void): void"
    ));
    // Property names in an object type count.
    assert!(!compatible(
        "onPress?: (e: { x: number }) => void",
        "onPress?: (event: { y: number }) => void"
    ));
    // A member's own name counts.
    assert!(!compatible(
        "onSelect?: (data: number) => void",
        "onPick?: (data: number) => void"
    ));
}

#[test]
fn declarations_and_members() {
    let file = "/** doc */\nexport interface ViewProps extends A, B {\n  /** x */\n  style?: StyleProp<ViewStyle>;\n  onPress?: (e: { x: number; y: number }) => void;\n  get value(): number;\n  (x: number): void;\n  [key: string]: unknown;\n}\nexport declare function f(a: number): void;\nexport declare function f(a: string): void;\nexport type T = { a: 1; b: 2 } | null;\nexport declare namespace JSX {\n  type Element = YNode;\n  interface Attr {\n    children: {};\n  }\n}\nexport type { JSX } from \"./types\";\nimport type { X } from \"./x\";\n";
    let d = declarations(file);
    let view = &d["ViewProps"];
    assert_eq!(view.header, "export interface ViewProps extends A, B");
    assert_eq!(
        view.members.keys().collect::<Vec<_>>(),
        ["()", "[index]", "get value", "onPress", "style"]
    );
    assert_eq!(d["f"].members[""].len(), 2);
    assert_eq!(
        d["T"].members[""],
        ["export type T = { a: 1; b: 2 } | null"]
    );
    assert_eq!(
        d["JSX"].members.keys().collect::<Vec<_>>(),
        ["Attr", "Element"]
    );
    assert!(d.contains_key("export type { JSX } from \"./types\""));
    assert!(!d.contains_key("X"));
}

#[test]
fn breaks_are_found() {
    let base = vec![(
        "nsh/index.d.ts".to_owned(),
        "export interface ButtonProps {\n  title: string;\n  kind?: \"a\" | \"b\";\n}\nexport declare function g(): void;\nexport interface Payload { x: number; }\n".to_owned(),
    )];
    let same = types(&base, &base);
    assert!(same.is_empty(), "{same:?}");
    let now = vec![(
        "nsh/index.d.ts".to_owned(),
        "export interface ButtonProps {\n  title: string;\n  kind?: \"a\";\n  size: number;\n  tone?: string;\n}\nexport interface Payload { x: number; y: number; }\n".to_owned(),
    )];
    let breaks = types(&base, &now);
    assert_eq!(breaks.len(), 3, "{breaks:#?}");
    assert!(breaks[0].contains("ButtonProps.kind"));
    assert!(breaks[1].contains("ButtonProps.size: added as required"));
    assert!(breaks[2].contains("g: removed"));
    assert_eq!(
        runtime(
            "[nsh]\na function\nb object\nb.c function\n",
            "[nsh]\na class\nb object\n"
        ),
        ["[nsh] b.c: removed"]
    );
}

/// `closed.txt`: an entry closes what a break starts with, itself and what
/// is under it; a line without a reason is an error.
#[test]
fn closures_name_an_entry_and_what_is_under_it() {
    let entries = closed("# closed\n[nsh] Text -- unsafe\n\nnsh/index.d.ts -- unsafe\n").unwrap();
    assert_eq!(entries, ["[nsh] Text", "nsh/index.d.ts"]);
    assert!(is_closed("[nsh] Text", "[nsh] Text: removed"));
    assert!(is_closed("[nsh] Text", "[nsh] Text#.m: removed"));
    assert!(!is_closed("[nsh] Text", "[nsh] TextInput: removed"));
    assert!(is_closed("a.d.ts: P", "a.d.ts: P.size: removed"));
    assert!(is_closed("nsh/index.d.ts", "nsh/index.d.ts: removed"));
    assert!(closed("[nsh] Text\n").is_err());
    assert!(closed("[nsh] Text -- \n").is_err());
}
