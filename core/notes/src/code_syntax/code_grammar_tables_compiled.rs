//! Word lists and rules of the compiled languages: the C family, the JVM ones, Go, Rust, Swift, Dart, Zig.

use super::CodeTokenKind::{Function, Keyword};
use super::code_grammar::{BASE, Grammar};

const C_COMMENTS: Option<(&str, &str)> = Some(("/*", "*/"));

/// `//` and `/* */` comments, `"` and `'` strings: the base of the C-like languages.
const C_LIKE: Grammar = Grammar { line_comments: &["//"], block_comment: C_COMMENTS, ..BASE };

pub(super) const RUST: Grammar = Grammar {
    keywords: &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for",
        "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
        "static", "struct", "super", "trait", "type", "unsafe", "use", "where", "while",
    ],
    types: &[
        "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64", "bool",
        "char", "str", "String", "Vec", "Option", "Result", "Box", "Rc", "Arc", "HashMap", "HashSet",
    ],
    constants: &["true", "false", "None", "Some", "Ok", "Err"],
    builtins: &[
        "println", "print", "format", "vec", "panic", "assert", "assert_eq", "eprintln", "unwrap", "expect", "clone",
        "iter", "collect", "into", "to_string", "to_owned", "len", "push", "map", "filter", "derive", "Debug", "Clone",
        "Default",
    ],
    rust_quirks: true,
    capitalized_types: true,
    ..C_LIKE
};

pub(super) const GO: Grammar = Grammar {
    keywords: &[
        "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough", "for", "func", "go",
        "goto", "if", "import", "interface", "map", "package", "range", "return", "select", "struct", "switch", "type",
        "var",
    ],
    types: &[
        "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "uintptr", "float32",
        "float64", "string", "bool", "byte", "rune", "error", "any", "complex128",
    ],
    constants: &["true", "false", "nil", "iota"],
    builtins: &[
        "fmt", "Println", "Printf", "Sprintf", "Errorf", "append", "len", "cap", "make", "new", "panic", "recover",
        "delete", "copy", "close", "err", "ctx", "context", "http", "json",
    ],
    quotes: b"\"'`",
    multiline_quotes: b"`",
    ..C_LIKE
};

pub(super) const SWIFT: Grammar = Grammar {
    keywords: &[
        "associatedtype", "class", "deinit", "enum", "extension", "fileprivate", "func", "import", "init", "inout",
        "internal", "let", "open", "operator", "private", "protocol", "public", "rethrows", "static", "struct",
        "subscript", "typealias", "var", "break", "case", "continue", "default", "defer", "do", "else", "fallthrough",
        "for", "guard", "if", "in", "repeat", "return", "switch", "where", "while", "as", "catch", "is", "throw",
        "throws", "try", "async", "await", "some", "any", "self", "Self", "super", "override", "mutating", "final",
        "lazy", "weak",
    ],
    types: &["Int", "Double", "Float", "String", "Bool", "Character", "Array", "Dictionary", "Set", "Optional", "Void"],
    constants: &["true", "false", "nil"],
    builtins: &["print", "View", "body", "State", "Binding", "Text", "VStack", "HStack", "Button"],
    quotes: b"\"",
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    ..C_LIKE
};

pub(super) const JAVA: Grammar = Grammar {
    keywords: &[
        "abstract", "assert", "break", "case", "catch", "class", "continue", "default", "do", "else", "enum", "extends",
        "final", "finally", "for", "if", "implements", "import", "instanceof", "interface", "native", "new", "package",
        "private", "protected", "public", "return", "static", "super", "switch", "synchronized", "this", "throw",
        "throws", "transient", "try", "volatile", "while", "var", "record", "yield", "sealed", "permits",
    ],
    types: &[
        "int", "long", "short", "byte", "float", "double", "boolean", "char", "void", "String", "Integer", "Long",
        "Object", "List", "Map", "Set", "ArrayList", "HashMap", "Optional",
    ],
    constants: &["true", "false", "null"],
    builtins: &["System", "out", "println", "printf", "length", "size", "add", "get", "put", "stream", "Override"],
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    ..C_LIKE
};

pub(super) const KOTLIN: Grammar = Grammar {
    keywords: &[
        "as", "break", "class", "continue", "do", "else", "for", "fun", "if", "in", "interface", "is", "object",
        "package", "return", "super", "this", "throw", "try", "typealias", "val", "var", "when", "while", "by", "catch",
        "constructor", "finally", "get", "import", "init", "set", "where", "abstract", "data", "enum", "open",
        "override", "private", "protected", "public", "sealed", "suspend", "companion", "inline", "lateinit",
        "internal",
    ],
    types: &["Int", "Long", "String", "Boolean", "Double", "Float", "Unit", "Any", "List", "Map", "Set", "Array"],
    constants: &["true", "false", "null"],
    builtins: &["println", "listOf", "mapOf", "setOf", "mutableListOf", "let", "apply", "also", "run", "launch"],
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    ..C_LIKE
};

const C_KEYWORDS: &[&str] = &[
    "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern", "for", "goto", "if",
    "inline", "register", "restrict", "return", "signed", "sizeof", "static", "struct", "switch", "typedef", "union",
    "unsigned", "volatile", "while",
];
const C_TYPES: &[&str] = &[
    "char", "double", "float", "int", "long", "short", "void", "size_t", "int8_t", "int16_t", "int32_t", "int64_t",
    "uint8_t", "uint16_t", "uint32_t", "uint64_t", "bool", "FILE",
];

pub(super) const C: Grammar = Grammar {
    keywords: C_KEYWORDS,
    types: C_TYPES,
    constants: &["NULL", "true", "false"],
    builtins: &["printf", "scanf", "malloc", "calloc", "free", "memcpy", "memset", "strlen", "strcmp", "main"],
    hash_directives: true,
    ..C_LIKE
};

pub(super) const CPP: Grammar = Grammar {
    keywords: &[
        "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern", "for", "goto", "if",
        "inline", "register", "return", "signed", "sizeof", "static", "struct", "switch", "typedef", "union",
        "unsigned", "volatile", "while", "class", "namespace", "template", "typename", "public", "private",
        "protected", "virtual", "override", "final", "friend", "operator", "new", "delete", "this", "throw", "try",
        "catch", "using", "constexpr", "decltype", "noexcept", "static_cast", "dynamic_cast", "reinterpret_cast",
        "const_cast", "explicit", "mutable", "co_await", "co_return", "co_yield",
    ],
    types: &[
        "char", "double", "float", "int", "long", "short", "void", "bool", "size_t", "std", "string", "vector", "map",
        "unordered_map", "set", "pair", "shared_ptr", "unique_ptr", "optional", "array",
    ],
    constants: &["true", "false", "nullptr", "NULL"],
    builtins: &["cout", "cin", "endl", "make_shared", "make_unique", "push_back", "size", "begin", "end", "main"],
    hash_directives: true,
    ..C_LIKE
};

pub(super) const CSHARP: Grammar = Grammar {
    keywords: &[
        "abstract", "as", "base", "break", "case", "catch", "checked", "class", "const", "continue", "default",
        "delegate", "do", "else", "enum", "event", "explicit", "extern", "finally", "fixed", "for", "foreach", "goto",
        "if", "implicit", "in", "interface", "internal", "is", "lock", "namespace", "new", "operator", "out",
        "override", "params", "private", "protected", "public", "readonly", "ref", "return", "sealed", "sizeof",
        "stackalloc", "static", "struct", "switch", "this", "throw", "try", "typeof", "unchecked", "unsafe", "using",
        "virtual", "volatile", "while", "async", "await", "var", "record", "get", "set", "init", "yield", "where",
    ],
    types: &[
        "bool", "byte", "char", "decimal", "double", "float", "int", "long", "object", "sbyte", "short", "string",
        "uint", "ulong", "ushort", "void", "List", "Dictionary", "Task", "IEnumerable",
    ],
    constants: &["true", "false", "null"],
    builtins: &["Console", "WriteLine", "ToString", "Count", "Add", "Select", "Where", "FirstOrDefault"],
    hash_directives: true,
    capitalized_types: true,
    ..C_LIKE
};

pub(super) const OBJECTIVE_C: Grammar = Grammar {
    keywords: &[
        "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern", "for", "if", "return",
        "sizeof", "static", "struct", "switch", "typedef", "union", "unsigned", "while", "self", "super", "id",
        "instancetype", "nonatomic", "strong", "weak", "readonly", "copy", "assign",
    ],
    types: C_TYPES,
    constants: &["YES", "NO", "nil", "Nil", "NULL", "true", "false"],
    builtins: &["NSLog", "NSString", "NSArray", "NSDictionary", "alloc", "init"],
    sigils: &[(b'@', Keyword)],
    hash_directives: true,
    capitalized_types: true,
    ..C_LIKE
};

pub(super) const DART: Grammar = Grammar {
    keywords: &[
        "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue",
        "covariant", "default", "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension",
        "external", "factory", "final", "finally", "for", "get", "if", "implements", "import", "in", "interface", "is",
        "late", "library", "mixin", "new", "on", "operator", "part", "required", "rethrow", "return", "set", "show",
        "static", "super", "switch", "sync", "this", "throw", "try", "typedef", "var", "void", "while", "with",
        "yield",
    ],
    types: &["int", "double", "num", "String", "bool", "List", "Map", "Set", "Future", "Stream", "Widget"],
    constants: &["true", "false", "null"],
    builtins: &["print", "setState", "build", "BuildContext", "StatelessWidget", "StatefulWidget", "Text"],
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    indent: 2,
    ..C_LIKE
};

pub(super) const SCALA: Grammar = Grammar {
    keywords: &[
        "abstract", "case", "catch", "class", "def", "do", "else", "extends", "final", "finally", "for", "if",
        "implicit", "import", "lazy", "match", "new", "object", "override", "package", "private", "protected",
        "return", "sealed", "super", "this", "throw", "trait", "try", "type", "val", "var", "while", "with", "yield",
        "given", "using", "enum", "then",
    ],
    types: &["Int", "Long", "String", "Boolean", "Double", "List", "Map", "Option", "Unit", "Any", "Seq"],
    constants: &["true", "false", "null", "None", "Some"],
    builtins: &["println", "map", "flatMap", "filter", "foreach"],
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    indent: 2,
    ..C_LIKE
};

pub(super) const ZIG: Grammar = Grammar {
    keywords: &[
        "align", "allowzero", "and", "anyframe", "anytype", "asm", "async", "await", "break", "callconv", "catch",
        "comptime", "const", "continue", "defer", "else", "enum", "errdefer", "error", "export", "extern", "fn", "for",
        "if", "inline", "noalias", "nosuspend", "opaque", "or", "orelse", "packed", "pub", "resume", "return",
        "struct", "suspend", "switch", "test", "threadlocal", "try", "union", "unreachable", "usingnamespace", "var",
        "volatile", "while",
    ],
    types: &["i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "usize", "isize", "f32", "f64", "bool", "void"],
    constants: &["true", "false", "null", "undefined"],
    builtins: &["std", "debug", "print", "allocator", "import"],
    line_comments: &["//"],
    block_comment: None,
    sigils: &[(b'@', Function)],
    ..BASE
};
