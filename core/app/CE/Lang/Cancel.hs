-- | The cancel family's per-language tables (plan v2.36 step 5; design
-- booklet docs/reference/residue-track.md §5), one `[cancel]` table in
-- each language document (CE.Lang names the order): `inert_string`
-- (kind 0's inert lines), `stub_statements`, `fixed_signature` and
-- `constructors` (kind 4). They are not flow rules and stay out of the
-- flow tables; every row is proven on its grammar by a unit leg
-- (cli/tests/unit/cancel/rows.rs; `constructors` in shell.rs). C++
-- reads C's table.
--
-- A stub statement is `[class, node kind, operand, head]`, read on a
-- body's top-level statement as the lowering left it (a wrapper
-- already unwrapped). The operand is '' (any), '-' (no named child) or
-- a chain of steps ('a/b'): a kind is the only named child of the
-- last, and a last step '*a|b' is one or more named children, every
-- one of a listed kind. The head is '' (any) or the statement's text
-- up to its first bracket or semicolon, whitespace folded (a head
-- ending in ')' is the whole text). `const` is the near miss: a return
-- of literals, its rows after the silent ones. A fixed signature is
-- `[holder kind, position, word]`, the holder on the unit's
-- ancestor-or-self chain below the next unit; the position's node, its
-- `@` and qualifier dropped, spells the word ('' = any); a position ''
-- asks for the word as a direct child token. A constructor is
-- `[unit kind, position, word]` read the same way on the unit itself
-- ('.' is the unit), with one symbolic word: '=class' is the unit's
-- own class's name, the unit named for the class that holds it (in
-- the class body or qualified `K::K`). A hollow constructor is not
-- read (ruling L4 of step 7): its work moved to the declarations or
-- went with a removed member, and the empty body says the type can be
-- built that way. `empty_body_absent` (plan v2.36 step 7) says the
-- grammar gives an empty unit no `body` field at all: such a unit
-- reads as zero statements, and the comments that explain it
-- (ruling L5) are its direct children. Every judged grammar was
-- probed (scripts/tsprobe); the languages without the row keep an
-- empty block node.
module CE.Lang.Cancel (python, typescript, rust, go, c, lua, java, r) where

-- | Python.
python :: String
python =
  "[cancel]\n\
  \# A string literal that is a whole statement is inert (kind 0's line\n\
  \# roles): only Python disables a block by wrapping it in a bare\n\
  \# string, so no other language's table has this row.\n\
  \inert_string = [['expression_statement', 'string']]\n\
  \# A raiser is any single raise; an all-null return is silent.\n\
  \stub_statements = [\n\
  \  ['empty', 'pass_statement', '', ''], ['empty', 'ellipsis', '', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'none', ''],\n\
  \  ['silent', 'return_statement', 'expression_list/*none', ''],\n\
  \  ['raiser', 'raise_statement', '', ''],\n\
  \  ['const', 'return_statement', 'integer', ''], ['const', 'return_statement', 'float', ''],\n\
  \  ['const', 'return_statement', 'string', ''], ['const', 'return_statement', 'true', ''],\n\
  \  ['const', 'return_statement', 'false', ''],\n\
  \  ['const', 'return_statement', 'expression_list/*integer|float|string|true|false|none', ''],\n\
  \]\n\
  \# An `@override` or `@abstractmethod` decorator fixes the signature.\n\
  \fixed_signature = [\n\
  \  ['decorated_definition', '@decorator', 'override'],\n\
  \  ['decorated_definition', '@decorator', 'abstractmethod'],\n\
  \]\n\
  \constructors = [['function_definition', 'name', '__init__']]\n"

-- | TypeScript.
typescript :: String
typescript =
  "[cancel]\n\
  \# An empty statement is no statement here (empty_kinds); an arrow's\n\
  \# expression body is its one statement, so its literal stands bare.\n\
  \stub_statements = [\n\
  \  ['empty', 'statement_block', '-', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'null', ''],\n\
  \  ['silent', 'return_statement', 'undefined', ''], ['silent', 'null', '', ''],\n\
  \  ['silent', 'undefined', '', ''],\n\
  \  ['raiser', 'throw_statement', '', ''],\n\
  \  ['const', 'return_statement', 'number', ''], ['const', 'return_statement', 'string', ''],\n\
  \  ['const', 'return_statement', 'true', ''], ['const', 'return_statement', 'false', ''],\n\
  \  ['const', 'number', '', ''], ['const', 'string', '', ''], ['const', 'true', '', ''],\n\
  \  ['const', 'false', '', ''],\n\
  \]\n\
  \fixed_signature = [\n\
  \  ['method_definition', '@override_modifier', ''],\n\
  \  ['class_declaration', '@class_heritage/@implements_clause', ''],\n\
  \  ['abstract_class_declaration', '@class_heritage/@implements_clause', ''],\n\
  \  ['class', '@class_heritage/@implements_clause', ''],\n\
  \]\n\
  \constructors = [['method_definition', 'name', 'constructor']]\n"

-- | Rust.
rust :: String
rust =
  "[cancel]\n\
  \# A block's tail expression is its last statement: `()` and a bare\n\
  \# literal stand alone; Rust has no null literal.\n\
  \stub_statements = [\n\
  \  ['empty', 'block', '-', ''],\n\
  \  ['silent', 'return_expression', '-', ''], ['silent', 'return_expression', 'unit_expression', ''],\n\
  \  ['silent', 'unit_expression', '', ''],\n\
  \  ['silent', 'identifier', '', 'None'], ['silent', 'call_expression', '', 'Ok(())'],\n\
  \  ['silent', 'return_expression', '', 'return None'], ['silent', 'return_expression', '', 'return Ok(())'],\n\
  \  ['raiser', 'macro_invocation', '', 'todo!'], ['raiser', 'macro_invocation', '', 'unimplemented!'],\n\
  \  ['raiser', 'macro_invocation', '', 'panic!'], ['raiser', 'macro_invocation', '', 'unreachable!'],\n\
  \  ['const', 'return_expression', 'integer_literal', ''], ['const', 'return_expression', 'float_literal', ''],\n\
  \  ['const', 'return_expression', 'string_literal', ''], ['const', 'return_expression', 'boolean_literal', ''],\n\
  \  ['const', 'integer_literal', '', ''], ['const', 'float_literal', '', ''],\n\
  \  ['const', 'string_literal', '', ''], ['const', 'boolean_literal', '', ''],\n\
  \]\n\
  \# A method of `impl Trait for Type` keeps the trait's signature.\n\
  \fixed_signature = [['impl_item', 'trait', '']]\n"

-- | Go.
go :: String
go =
  "[cancel]\n\
  \# A return's values sit in an expression_list. No fixed_signature:\n\
  \# a Go type satisfies an interface without saying so, so no syntax\n\
  \# shows the contract.\n\
  \stub_statements = [\n\
  \  ['empty', 'block', '-', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'expression_list/*nil', ''],\n\
  \  ['raiser', 'call_expression', '', 'panic'],\n\
  \  ['const', 'return_statement',\n\
  \    'expression_list/*int_literal|float_literal|interpreted_string_literal|raw_string_literal|true|false|nil', ''],\n\
  \]\n"

-- | C.
c :: String
c =
  "[cancel]\n\
  \# `NULL` and `nullptr` parse as one `null` kind. The raiser is C++'s\n\
  \# throw: C has no raise statement, so in a C file that row never\n\
  \# meets a node.\n\
  \stub_statements = [\n\
  \  ['empty', 'compound_statement', '-', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'null', ''],\n\
  \  ['raiser', 'throw_statement', '', ''],\n\
  \  ['const', 'return_statement', 'number_literal', ''], ['const', 'return_statement', 'string_literal', ''],\n\
  \  ['const', 'return_statement', 'true', ''], ['const', 'return_statement', 'false', ''],\n\
  \]\n\
  \# A C++ `override` or `final` specifier on the declarator (a pointer\n\
  \# return nests it one level), or the `virtual` token. C has no\n\
  \# methods, so in a C file neither row ever meets a node.\n\
  \fixed_signature = [\n\
  \  ['function_definition', 'declarator/@virtual_specifier|declarator/declarator/@virtual_specifier', ''],\n\
  \  ['function_definition', '', 'virtual'],\n\
  \]\n\
  \# A C++ constructor is the definition named for its own class: only\n\
  \# a constructor may bear that name, so the name alone tells it, with\n\
  \# or without a `type` field (a macro before it reads as one). C has\n\
  \# no classes, so in a C file the row never meets a node.\n\
  \constructors = [['function_definition', '.', '=class']]\n"

-- | Lua.
lua :: String
lua =
  "[cancel]\n\
  \# A return's values sit in an expression_list. No fixed_signature: Lua\n\
  \# declares no interface or override, so no syntax shows a contract.\n\
  \stub_statements = [\n\
  \  ['empty', 'do_statement', '-', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'expression_list/*nil', ''],\n\
  \  ['raiser', 'function_call', '', 'error'],\n\
  \  ['const', 'return_statement', 'expression_list/*number|string|true|false|nil', ''],\n\
  \]\n\
  \# An empty function has no `body` field: tree-sitter-lua leaves the\n\
  \# empty block out (`function M.a() end` is the parameters and `end`),\n\
  \# and a comment in it hangs under the unit itself. Such a unit reads\n\
  \# as zero statements, its comments those directly under it.\n\
  \empty_body_absent = true\n"

-- | Java.
java :: String
java =
  "[cancel]\n\
  \stub_statements = [\n\
  \  ['empty', 'block', '-', ''],\n\
  \  ['silent', 'return_statement', '-', ''], ['silent', 'return_statement', 'null_literal', ''],\n\
  \  ['raiser', 'throw_statement', '', ''],\n\
  \  ['const', 'return_statement', 'decimal_integer_literal', ''],\n\
  \  ['const', 'return_statement', 'decimal_floating_point_literal', ''],\n\
  \  ['const', 'return_statement', 'string_literal', ''], ['const', 'return_statement', 'true', ''],\n\
  \  ['const', 'return_statement', 'false', ''],\n\
  \]\n\
  \fixed_signature = [\n\
  \  ['method_declaration', '@modifiers/@marker_annotation', 'Override'],\n\
  \  ['method_declaration', '@modifiers/@annotation', 'Override'],\n\
  \]\n\
  \constructors = [['constructor_declaration', '.', ''], ['compact_constructor_declaration', '.', '']]\n"

-- | R.
r :: String
r =
  "[cancel]\n\
  \# A body's last expression is its value, so a bare NULL or literal\n\
  \# stands alone; `return` is a call, matched by its whole text. No\n\
  \# fixed_signature: an R function declares no contract (an S4 method\n\
  \# is registered by a call, not by syntax on the function).\n\
  \stub_statements = [\n\
  \  ['empty', 'braced_expression', '-', ''],\n\
  \  ['silent', 'null', '', ''], ['silent', 'call', '', 'return()'],\n\
  \  ['silent', 'call', '', 'return(NULL)'], ['silent', 'call', '', 'invisible(NULL)'],\n\
  \  ['raiser', 'call', '', 'stop'],\n\
  \  ['const', 'float', '', ''], ['const', 'integer', '', ''], ['const', 'string', '', ''],\n\
  \  ['const', 'true', '', ''], ['const', 'false', '', ''],\n\
  \]\n"
