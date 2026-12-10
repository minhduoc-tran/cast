//! Word lists and rules of the scripting, web and query languages (the compiled ones are in
//! `code_grammar_tables_compiled`).

pub(super) use super::code_grammar_tables_compiled::*;
use super::CodeTokenKind::{Constant, Function, Property};
use super::code_grammar::{BASE, Grammar};

const C_COMMENTS: Option<(&str, &str)> = Some(("/*", "*/"));

pub(super) const BASH: Grammar = Grammar {
    keywords: &[
        "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac", "in", "function",
        "return", "local", "export", "readonly", "declare", "unset", "shift", "break", "continue", "exit", "source",
        "alias", "select", "time", "set", "trap", "eval", "exec",
    ],
    constants: &["true", "false"],
    builtins: &[
        "echo", "printf", "cd", "pwd", "ls", "cat", "grep", "sed", "awk", "find", "xargs", "mkdir", "rm", "cp", "mv",
        "chmod", "chown", "curl", "wget", "git", "npm", "npx", "yarn", "pnpm", "cargo", "brew", "sudo", "test", "read",
        "kill", "ps", "tail", "head", "sort", "uniq", "wc", "tr", "cut", "tee", "touch", "ln", "which", "env", "docker",
        "kubectl", "ssh", "scp", "tar", "unzip", "python3", "node",
    ],
    line_comments: &["#"],
    sigils: &[(b'$', Property)],
    indent: 2,
    ..BASE
};

const JS_KEYWORDS: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
    "else", "export", "extends", "finally", "for", "from", "function", "if", "import", "in", "instanceof", "let", "new",
    "of", "return", "static", "super", "switch", "this", "throw", "try", "typeof", "var", "void", "while", "with",
    "yield", "get", "set", "as",
];
const JS_CONSTANTS: &[&str] = &["true", "false", "null", "undefined", "NaN", "Infinity"];
const JS_BUILTINS: &[&str] = &[
    "console", "log", "error", "warn", "window", "document", "require", "module", "exports", "process", "setTimeout",
    "setInterval", "clearTimeout", "fetch", "parseInt", "parseFloat", "addEventListener", "querySelector", "length",
    "push", "map", "filter", "reduce", "forEach", "find", "includes", "then", "catch", "JSON", "stringify", "parse",
    "Object", "keys", "values", "entries", "Promise", "resolve", "reject", "useState", "useEffect", "useMemo",
    "useCallback", "useRef", "props", "children",
];

pub(super) const JAVASCRIPT: Grammar = Grammar {
    keywords: JS_KEYWORDS,
    types: &["Array", "Object", "String", "Number", "Boolean", "Promise", "Map", "Set", "Date", "RegExp", "Error"],
    constants: JS_CONSTANTS,
    builtins: JS_BUILTINS,
    line_comments: &["//"],
    block_comment: C_COMMENTS,
    quotes: b"\"'`",
    multiline_quotes: b"`",
    ident_extra: b"$",
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    jsx: true,
    indent: 2,
    ..BASE
};

pub(super) const TYPESCRIPT: Grammar = Grammar {
    keywords: &[
        "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
        "else", "export", "extends", "finally", "for", "from", "function", "if", "import", "in", "instanceof", "let",
        "new", "of", "return", "static", "super", "switch", "this", "throw", "try", "typeof", "var", "void", "while",
        "with", "yield", "get", "set", "as", "interface", "type", "enum", "implements", "private", "public",
        "protected", "readonly", "declare", "namespace", "abstract", "keyof", "infer", "is", "satisfies", "override",
        "module", "unique",
    ],
    types: &[
        "string", "number", "boolean", "any", "unknown", "never", "object", "bigint", "symbol", "Array", "Promise",
        "Record", "Partial", "Required", "Readonly", "Pick", "Omit", "ReturnType", "Map", "Set", "Date", "Error",
    ],
    ..JAVASCRIPT
};

pub(super) const PYTHON: Grammar = Grammar {
    keywords: &[
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
        "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass",
        "raise", "return", "try", "while", "with", "yield", "match", "case",
    ],
    types: &["int", "float", "str", "bool", "list", "dict", "tuple", "set", "bytes", "object", "Exception"],
    constants: &["True", "False", "None"],
    builtins: &[
        "print", "len", "range", "enumerate", "zip", "open", "isinstance", "super", "self", "cls", "sorted", "map",
        "filter", "sum", "min", "max", "abs", "input", "type", "format", "append", "extend", "items", "keys", "values",
        "get", "split", "join", "strip", "replace", "__init__", "__name__", "__main__", "dataclass", "property",
    ],
    line_comments: &["#"],
    triple_quotes: true,
    sigils: &[(b'@', Function)],
    capitalized_types: true,
    ..BASE
};

pub(super) const PHP: Grammar = Grammar {
    keywords: &[
        "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone", "const", "continue",
        "declare", "default", "do", "echo", "else", "elseif", "empty", "extends", "final", "finally", "fn", "for",
        "foreach", "function", "global", "if", "implements", "include", "include_once", "instanceof", "interface",
        "isset", "list", "match", "namespace", "new", "or", "print", "private", "protected", "public", "readonly",
        "require", "require_once", "return", "static", "switch", "throw", "trait", "try", "unset", "use", "var",
        "while", "xor", "yield",
    ],
    types: &["int", "float", "string", "bool", "array", "object", "mixed", "void", "self", "parent"],
    constants: &["true", "false", "null", "TRUE", "FALSE", "NULL"],
    builtins: &["count", "strlen", "explode", "implode", "array_map", "array_filter", "json_encode", "json_decode"],
    line_comments: &["//", "#"],
    block_comment: C_COMMENTS,
    sigils: &[(b'$', Property)],
    capitalized_types: true,
    ..BASE
};

pub(super) const RUBY: Grammar = Grammar {
    keywords: &[
        "alias", "and", "begin", "break", "case", "class", "def", "defined?", "do", "else", "elsif", "end", "ensure",
        "for", "if", "in", "module", "next", "not", "or", "redo", "rescue", "retry", "return", "self", "super", "then",
        "undef", "unless", "until", "when", "while", "yield", "require", "require_relative", "attr_accessor",
        "attr_reader", "private", "protected", "include", "extend",
    ],
    constants: &["true", "false", "nil"],
    builtins: &["puts", "print", "each", "map", "select", "reduce", "new", "initialize", "to_s", "length"],
    line_comments: &["#"],
    ident_trailing: b"?!",
    sigils: &[(b'@', Property), (b':', Constant)],
    capitalized_types: true,
    indent: 2,
    ..BASE
};

pub(super) const LUA: Grammar = Grammar {
    keywords: &[
        "and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in", "local", "not", "or",
        "repeat", "return", "then", "until", "while",
    ],
    constants: &["true", "false", "nil"],
    builtins: &["print", "pairs", "ipairs", "require", "table", "string", "math", "tostring", "tonumber", "type"],
    line_comments: &["--"],
    block_comment: Some(("--[[", "]]")),
    indent: 2,
    ..BASE
};

pub(super) const ELIXIR: Grammar = Grammar {
    keywords: &[
        "after", "alias", "and", "case", "catch", "cond", "def", "defmodule", "defp", "defstruct", "defmacro",
        "defimpl", "defprotocol", "do", "else", "end", "fn", "for", "if", "import", "in", "not", "or", "quote", "raise",
        "receive", "require", "rescue", "try", "unless", "unquote", "use", "when", "with",
    ],
    constants: &["true", "false", "nil"],
    builtins: &["IO", "puts", "inspect", "Enum", "map", "Map", "List", "String", "GenServer"],
    line_comments: &["#"],
    triple_quotes: true,
    ident_trailing: b"?!",
    sigils: &[(b':', Constant), (b'@', Property)],
    capitalized_types: true,
    indent: 2,
    ..BASE
};

pub(super) const R: Grammar = Grammar {
    keywords: &["if", "else", "repeat", "while", "function", "for", "in", "next", "break", "return", "library"],
    constants: &["TRUE", "FALSE", "NULL", "NA", "Inf", "NaN"],
    builtins: &["print", "paste", "c", "list", "vector", "length", "mean", "sum", "data.frame", "require", "ggplot"],
    line_comments: &["#"],
    ident_extra: b".",
    indent: 2,
    ..BASE
};

pub(super) const POWERSHELL: Grammar = Grammar {
    keywords: &[
        "begin", "break", "catch", "class", "continue", "data", "do", "dynamicparam", "else", "elseif", "end", "exit",
        "filter", "finally", "for", "foreach", "function", "if", "in", "param", "process", "return", "switch", "throw",
        "trap", "try", "until", "using", "while",
    ],
    builtins: &["Write-Host", "Write-Output", "Get-ChildItem", "Get-Content", "Set-Location", "New-Item"],
    line_comments: &["#"],
    block_comment: Some(("<#", "#>")),
    ignore_case: true,
    ident_extra: b"-",
    sigils: &[(b'$', Property)],
    ..BASE
};

pub(super) const SQL: Grammar = Grammar {
    keywords: &[
        "select", "from", "where", "and", "or", "not", "insert", "into", "values", "update", "set", "delete", "create",
        "table", "drop", "alter", "add", "column", "index", "view", "join", "inner", "left", "right", "outer", "full",
        "cross", "on", "as", "group", "by", "order", "having", "limit", "offset", "distinct", "union", "all", "exists",
        "in", "between", "like", "ilike", "is", "case", "when", "then", "else", "end", "primary", "key", "foreign",
        "references", "unique", "default", "check", "constraint", "begin", "commit", "rollback", "transaction", "with",
        "returning", "asc", "desc", "if", "database", "schema", "grant", "revoke", "trigger", "procedure", "function",
        "returns", "declare", "cascade", "using", "conflict", "do", "nothing",
    ],
    types: &[
        "int", "integer", "bigint", "smallint", "serial", "bigserial", "varchar", "char", "text", "boolean", "bool",
        "date", "time", "timestamp", "timestamptz", "interval", "numeric", "decimal", "float", "real", "double", "uuid",
        "json", "jsonb", "blob", "bytea",
    ],
    constants: &["true", "false", "null"],
    builtins: &["count", "sum", "avg", "min", "max", "coalesce", "now", "lower", "upper", "length", "cast"],
    line_comments: &["--"],
    block_comment: C_COMMENTS,
    quotes: b"'\"`",
    ignore_case: true,
    indent: 2,
    ..BASE
};

pub(super) const GRAPHQL: Grammar = Grammar {
    keywords: &[
        "query", "mutation", "subscription", "fragment", "on", "type", "input", "enum", "interface", "schema", "extend",
        "scalar", "union", "directive", "implements",
    ],
    types: &["Int", "Float", "String", "Boolean", "ID"],
    constants: &["true", "false", "null"],
    line_comments: &["#"],
    quotes: b"\"",
    triple_quotes: true,
    sigils: &[(b'$', Property), (b'@', Function)],
    capitalized_types: true,
    indent: 2,
    ..BASE
};

pub(super) const DOCKERFILE: Grammar = Grammar {
    keywords: &[
        "FROM", "RUN", "CMD", "LABEL", "EXPOSE", "ENV", "ADD", "COPY", "ENTRYPOINT", "VOLUME", "USER", "WORKDIR",
        "ARG", "ONBUILD", "STOPSIGNAL", "HEALTHCHECK", "SHELL", "AS", "MAINTAINER",
    ],
    builtins: BASH.builtins,
    line_comments: &["#"],
    sigils: &[(b'$', Property)],
    ..BASE
};

pub(super) const MAKEFILE: Grammar = Grammar {
    keywords: &["ifeq", "ifneq", "ifdef", "ifndef", "else", "endif", "include", "define", "endef", "export", "override"],
    builtins: BASH.builtins,
    line_comments: &["#"],
    sigils: &[(b'$', Property)],
    ..BASE
};

pub(super) const HASKELL: Grammar = Grammar {
    keywords: &[
        "case", "class", "data", "default", "deriving", "do", "else", "foreign", "if", "import", "in", "infix",
        "infixl", "infixr", "instance", "let", "module", "newtype", "of", "then", "type", "where", "qualified", "as",
        "hiding",
    ],
    types: &["Int", "Integer", "String", "Bool", "Maybe", "IO", "Either", "Double", "Char"],
    constants: &["True", "False", "Nothing", "Just"],
    builtins: &["putStrLn", "print", "map", "filter", "foldr", "foldl", "show", "return", "pure", "fmap"],
    line_comments: &["--"],
    block_comment: Some(("{-", "-}")),
    quotes: b"\"",
    capitalized_types: true,
    indent: 2,
    ..BASE
};
