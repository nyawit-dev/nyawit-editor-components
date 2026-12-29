//! Definisi bahasa bawaan; semuanya melewati jalur registry yang sama
//! dengan bahasa custom pengguna.

use crate::definition::{
    BlockComment, IndentConfig, InjectionRule, LanguageConfig, LanguageDefinition,
};

fn words(list: &str) -> Vec<String> {
    list.split_whitespace().map(str::to_owned).collect()
}

fn base() -> LanguageConfig {
    LanguageConfig::default()
}

/// Definisi Rust: grammar tree-sitter bila fitur aktif, selain itu
/// tokenizer fallback dari konfigurasi yang sama.
pub fn rust() -> LanguageDefinition {
    let mut config = base();
    config.keywords = words(
        "as async await const crate dyn enum extern fn impl in let mod move mut pub ref static struct trait type unsafe use where",
    );
    config.control_keywords = words("break continue else for if loop match return while");
    config.constants = words("true false None Some Ok Err");
    config.builtin_types = words(
        "bool char str i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 String Vec Option Result Box Self",
    );
    config.line_comments = vec!["//".to_owned()];
    config.block_comments = vec![BlockComment::new("/*", "*/", true)];
    config.string_quotes = vec!['"'];
    config.raw_strings = true;
    config.lifetimes = true;
    config.attribute_prefixes = vec!["#[".to_owned(), "#![".to_owned()];
    let definition = LanguageDefinition::new("rust", "Rust")
        .with_extensions(["rs"])
        .with_aliases(["rs"])
        .with_config(config)
        .with_highlights_query(
            "(line_comment) @comment\n(block_comment) @comment\n(string_literal) @string\n(raw_string_literal) @string\n(char_literal) @string\n(integer_literal) @number\n(float_literal) @number\n(boolean_literal) @constant\n(type_identifier) @type\n(primitive_type) @type\n(field_identifier) @property\n(attribute_item) @attribute\n(inner_attribute_item) @attribute\n(lifetime) @attribute\n(function_item name: (identifier) @function)\n(call_expression function: (identifier) @function.call)\n(macro_invocation macro: (identifier) @function.call)\n[\"fn\" \"let\" \"pub\" \"struct\" \"enum\" \"impl\" \"trait\" \"mod\" \"use\" \"const\" \"static\" \"mut\" \"ref\" \"move\" \"type\" \"where\" \"async\" \"await\" \"dyn\" \"unsafe\" \"extern\" \"crate\" \"self\" \"super\" \"as\" \"in\"] @keyword\n[\"if\" \"else\" \"match\" \"for\" \"while\" \"loop\" \"return\" \"break\" \"continue\"] @keyword.control\n(identifier) @variable\n",
        );
    #[cfg(feature = "tree-sitter-rust")]
    let definition = definition.with_grammar(|| tree_sitter_rust::LANGUAGE.into());
    definition
}

/// Definisi JSON (juga mendukung komentar `//` dan `/* */` untuk `.jsonc`).
pub fn json() -> LanguageDefinition {
    let mut config = base();
    config.constants = words("true false null");
    config.line_comments = vec!["//".to_owned()];
    config.block_comments = vec![BlockComment::new("/*", "*/", false)];
    config.string_quotes = vec!['"'];
    config.key_value_pairs = true;
    config.auto_close_quotes = vec!['"'];
    let definition = LanguageDefinition::new("json", "JSON")
        .with_extensions(["json", "jsonc"])
        .with_config(config)
        .with_highlights_query(
            "(pair key: (string) @property)\n(string) @string\n(number) @number\n[(true) (false) (null)] @constant\n",
        );
    #[cfg(feature = "tree-sitter-json")]
    let definition = definition.with_grammar(|| tree_sitter_json::LANGUAGE.into());
    definition
}

/// Definisi Kotlin (tokenizer fallback; crate grammar Kotlin yang
/// tersedia belum kompatibel dengan tree-sitter yang dipakai).
pub fn kotlin() -> LanguageDefinition {
    let mut config = base();
    config.keywords = words(
        "abstract actual annotation as by class companion const constructor data dynamic enum expect external final fun get import in infix init inline inner interface internal is lateinit native noinline object open operator out override package private protected public reified sealed set static super suspend tailrec this typealias typeof val var vararg virtual volatile where",
    );
    config.control_keywords =
        words("break catch continue do else finally for if return throw try when while");
    config.constants = words("true false null");
    config.builtin_types = words(
        "Any Boolean Byte Char Double Float Int Long Nothing Number Short String UInt ULong Unit List Map Set MutableList MutableMap",
    );
    config.line_comments = vec!["//".to_owned()];
    config.block_comments = vec![BlockComment::new("/*", "*/", true)];
    config.string_quotes = vec!['"', '\''];
    config.triple_quoted_strings = true;
    config.string_interpolation = true;
    config.decorators = true;
    LanguageDefinition::new("kotlin", "Kotlin")
        .with_extensions(["kt", "kts"])
        .with_aliases(["kt", "kts"])
        .with_config(config)
}

const TYPESCRIPT_HIGHLIGHTS_QUERY: &str = "(comment) @comment\n(string) @string\n(template_string) @string\n(number) @number\n[(true) (false) (null) (undefined)] @constant\n(type_identifier) @type\n(predefined_type) @type\n(property_identifier) @property\n(function_declaration name: (identifier) @function)\n(call_expression function: (identifier) @function.call)\n[\"const\" \"let\" \"var\" \"function\" \"class\" \"extends\" \"new\" \"import\" \"from\" \"export\" \"default\" \"interface\" \"type\" \"enum\" \"implements\" \"public\" \"private\" \"protected\" \"readonly\" \"abstract\" \"declare\" \"namespace\" \"async\" \"await\" \"typeof\" \"instanceof\" \"in\" \"of\" \"delete\" \"void\" \"yield\" \"static\" \"get\" \"set\"] @keyword\n[\"if\" \"else\" \"for\" \"while\" \"do\" \"switch\" \"case\" \"return\" \"break\" \"continue\" \"throw\" \"try\" \"catch\" \"finally\"] @keyword.control\n(identifier) @variable\n";

fn typescript_config() -> LanguageConfig {
    let mut config = javascript_config();
    config.keywords.extend(words(
        "abstract declare enum implements interface namespace private protected public readonly type keyof infer is satisfies",
    ));
    config.builtin_types = words(
        "string number boolean object symbol bigint undefined never unknown any void Promise Array Record Map Set Date",
    );
    config
}

/// Definisi TypeScript.
pub fn typescript() -> LanguageDefinition {
    let definition = LanguageDefinition::new("typescript", "TypeScript")
        .with_extensions(["ts", "mts", "cts"])
        .with_aliases(["ts"])
        .with_config(typescript_config())
        .with_highlights_query(TYPESCRIPT_HIGHLIGHTS_QUERY);
    #[cfg(feature = "tree-sitter-typescript")]
    let definition = definition.with_grammar(|| tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into());
    definition
}

/// Definisi TSX (TypeScript dengan JSX; memakai `LANGUAGE_TSX`).
pub fn tsx() -> LanguageDefinition {
    let mut config = typescript_config();
    config.markup_tags = true;
    let definition = LanguageDefinition::new("tsx", "TSX")
        .with_extensions(["tsx"])
        .with_aliases(["tsx"])
        .with_config(config)
        .with_highlights_query(TYPESCRIPT_HIGHLIGHTS_QUERY);
    #[cfg(feature = "tree-sitter-typescript")]
    let definition = definition.with_grammar(|| tree_sitter_typescript::LANGUAGE_TSX.into());
    definition
}

fn javascript_config() -> LanguageConfig {
    let mut config = base();
    config.keywords = words(
        "async await class const delete extends from function get import in instanceof let new of set static super this typeof var void yield",
    );
    config.control_keywords = words(
        "break case catch continue default do else finally for if return switch throw try while",
    );
    config.constants = words("true false null undefined NaN Infinity");
    config.builtin_types =
        words("Array Boolean Date Error Map Number Object Promise RegExp Set String Symbol");
    config.line_comments = vec!["//".to_owned()];
    config.block_comments = vec![BlockComment::new("/*", "*/", false)];
    config.string_quotes = vec!['"', '\''];
    config.template_quote = Some('`');
    config.decorators = true;
    config.indent = IndentConfig::spaces(2);
    config
}

/// Definisi JavaScript.
pub fn javascript() -> LanguageDefinition {
    let definition = LanguageDefinition::new("javascript", "JavaScript")
        .with_extensions(["js", "mjs", "cjs", "jsx"])
        .with_aliases(["js", "jsx", "node"])
        .with_config(javascript_config())
        .with_highlights_query(
            "(comment) @comment\n(string) @string\n(template_string) @string\n(number) @number\n[(true) (false) (null) (undefined)] @constant\n(property_identifier) @property\n(function_declaration name: (identifier) @function)\n(call_expression function: (identifier) @function.call)\n[\"const\" \"let\" \"var\" \"function\" \"class\" \"extends\" \"new\" \"import\" \"from\" \"export\" \"default\" \"async\" \"await\" \"typeof\" \"instanceof\" \"in\" \"of\" \"delete\" \"void\" \"yield\" \"static\" \"get\" \"set\"] @keyword\n[\"if\" \"else\" \"for\" \"while\" \"do\" \"switch\" \"case\" \"return\" \"break\" \"continue\" \"throw\" \"try\" \"catch\" \"finally\"] @keyword.control\n(identifier) @variable\n",
        );
    #[cfg(feature = "tree-sitter-javascript")]
    let definition = definition.with_grammar(|| tree_sitter_javascript::LANGUAGE.into());
    definition
}

/// Definisi Python.
pub fn python() -> LanguageDefinition {
    let mut config = base();
    config.keywords = words(
        "and as assert async await class def del from global import in is lambda nonlocal not or pass with yield",
    );
    config.control_keywords =
        words("break continue elif else except finally for if raise return try while");
    config.constants = words("True False None");
    config.builtin_types =
        words("bool bytearray bytes dict float frozenset int list object set str tuple");
    config.line_comments = vec!["#".to_owned()];
    config.string_quotes = vec!['"', '\''];
    config.triple_quoted_strings = true;
    config.decorators = true;
    config.auto_close_quotes = vec!['"', '\''];
    let definition = LanguageDefinition::new("python", "Python")
        .with_extensions(["py", "pyi"])
        .with_aliases(["py", "python3"])
        .with_config(config)
        .with_highlights_query(
            "(comment) @comment\n(string) @string\n(integer) @number\n(float) @number\n[(true) (false) (none)] @constant\n(function_definition name: (identifier) @function)\n(call function: (identifier) @function.call)\n(decorator) @attribute\n[\"def\" \"class\" \"import\" \"from\" \"as\" \"pass\" \"lambda\" \"with\" \"global\" \"nonlocal\" \"assert\" \"del\" \"async\" \"await\" \"yield\" \"and\" \"or\" \"not\" \"in\" \"is\"] @keyword\n[\"if\" \"elif\" \"else\" \"for\" \"while\" \"return\" \"break\" \"continue\" \"try\" \"except\" \"finally\" \"raise\"] @keyword.control\n(identifier) @variable\n",
        );
    #[cfg(feature = "tree-sitter-python")]
    let definition = definition.with_grammar(|| tree_sitter_python::LANGUAGE.into());
    definition
}

/// Definisi Markdown dengan injection pagar kode.
pub fn markdown() -> LanguageDefinition {
    let mut config = base();
    config.string_quotes = Vec::new();
    config.headings = true;
    config.markdown_inline = true;
    config.markup_tags = true;
    config.auto_close_quotes = Vec::new();
    config.indent = IndentConfig::spaces(2);
    LanguageDefinition::new("markdown", "Markdown")
        .with_extensions(["md", "markdown", "mdx"])
        .with_file_names(["README.md"])
        .with_aliases(["md"])
        .with_config(config)
        .with_injection(InjectionRule::MarkdownFence)
}

/// Definisi YAML.
pub fn yaml() -> LanguageDefinition {
    let mut config = base();
    config.keywords = words("yes no on off");
    config.constants = words("true false null ~");
    config.line_comments = vec!["#".to_owned()];
    config.string_quotes = vec!['"', '\''];
    config.key_value_pairs = true;
    config.indent = IndentConfig::spaces(2);
    let definition = LanguageDefinition::new("yaml", "YAML")
        .with_extensions(["yaml", "yml"])
        .with_aliases(["yml"])
        .with_config(config)
        .with_highlights_query(
            "(comment) @comment\n(string_scalar) @string\n(double_quote_scalar) @string\n(single_quote_scalar) @string\n(integer_scalar) @number\n(float_scalar) @number\n[(true) (false) (null)] @constant\n(block_mapping_pair key: (flow_node) @property)\n",
        );
    #[cfg(feature = "tree-sitter-yaml")]
    let definition = definition.with_grammar(|| tree_sitter_yaml::LANGUAGE.into());
    definition
}

/// Definisi TOML.
pub fn toml() -> LanguageDefinition {
    let mut config = base();
    config.constants = words("true false");
    config.line_comments = vec!["#".to_owned()];
    config.string_quotes = vec!['"', '\''];
    config.triple_quoted_strings = true;
    config.key_value_pairs = true;
    config.table_headers = true;
    config.indent = IndentConfig::spaces(2);
    let definition = LanguageDefinition::new("toml", "TOML")
        .with_extensions(["toml"])
        .with_file_names(["Cargo.toml", "pyproject.toml"])
        .with_config(config)
        .with_highlights_query(
            "(comment) @comment\n(string) @string\n(integer) @number\n(float) @number\n(boolean) @constant\n(bare_key) @property\n(table_header) @tag\n",
        );
    #[cfg(feature = "tree-sitter-toml")]
    let definition = definition.with_grammar(|| tree_sitter_toml_ng::LANGUAGE.into());
    definition
}

/// Definisi teks polos tanpa highlight.
pub fn plain_text() -> LanguageDefinition {
    let mut config = base();
    config.string_quotes = Vec::new();
    config.auto_close_quotes = Vec::new();
    config.operators = String::new();
    LanguageDefinition::new("plain-text", "Plain Text")
        .with_extensions(["txt", "text"])
        .with_aliases(["plain", "text", "plaintext"])
        .with_config(config)
}

/// Semua definisi bahasa bawaan, siap didaftarkan ke registry.
pub fn builtin_definitions() -> Vec<LanguageDefinition> {
    vec![
        rust(),
        json(),
        kotlin(),
        typescript(),
        tsx(),
        javascript(),
        python(),
        markdown(),
        yaml(),
        toml(),
        plain_text(),
    ]
}
