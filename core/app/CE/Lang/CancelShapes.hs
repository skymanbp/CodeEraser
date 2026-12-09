-- | The cancel table's rows for kinds 1-3 (plan v2.36 step 6; design
-- booklet docs/reference/residue-track.md §5), appended to each
-- language's `[cancel]` table (CE.Lang.Cancel). Every row is proven on
-- its grammar by a unit leg (cli/tests/unit/cancel/rows.rs). C++ reads
-- C's table.
--
-- - `false_literals` `[node kind, text]` ('' = any text): a condition
--   that is this node is literally false, by the language's own truth
--   rule (ruling A4 of step 6); a number counts only when its text is
--   exactly `0`. Rust, Go and Java conditions are typed, so `false` is
--   their only false literal.
-- - `groups` `[node kind]`: a wrapper read through to its one named
--   child (parentheses, C++'s condition clause).
-- - `conjunctions` `[node kind, left, right, operator]`: a condition
--   that is a chain of this operator is false when one operand at its
--   top level is.
-- - `guards` `[node kind, condition field, body field]`: the
--   conditionals kind 1 reads. A condition field '' is the first named
--   child that is not the body (Go's `for cond {}`); a body field '' is
--   every named child but the condition and the `alternative` (`#if`).
-- - `jump_before_run` (way (u), ruling J1 of step 6): a call-shaped
--   statement may be a macro that jumps (C and C++ `#define`, Rust
--   `macro_rules!`), so the flow judgment cannot see every jump: an
--   unreachable run is read only right after a jump statement. The
--   other languages have no such macros and leave it false.
-- - `redefinition`: a later definition of the same name silently
--   replaces an earlier one at run time. Python, Lua and R rebind the
--   name; in TypeScript (duplicate function implementation), Rust
--   (E0428), Go (redeclared), C, C++ and Java (already defined) the
--   second definition does not compile, so those tables say false.
-- - `lists` `[node kind]` and `decorators` `[node kind]` (way (n),
--   ruling C4 of step 6): the statement lists a definition and its later
--   redefinition must both be members of, and the wrapper a decorated
--   definition stands in (looked through to find the member; a decorated
--   definition is not read — a decorator may register instead of
--   replace).
-- - `additive` `[node kind, left, right, plus, minus]`: one sum's
--   flattened chain. Multiplication and division are not read: `x * k /
--   k` is not `x` in integer or floating arithmetic, so that pair does
--   not cancel.
-- - `name_leaves` `[node kind]` and `call_nodes` `[node kind]` (way (a),
--   rulings C1 and C2): a term of a sum is read only when it holds a name
--   leaf (a literal has no identity) and holds no call (two calls are two
--   evaluations).
-- - `unevaluated` `[node kind]` (way (a), ruling C3): an operand the
--   language never evaluates; a sum under one is not read. Only C and
--   C++ have such operands among these languages (`sizeof`, `alignof`,
--   C++'s `decltype` and `noexcept`), so only their table has the row.
-- - `calls` `[statement kind, call kind, function field, member kind,
--   receiver field, method field]`: a statement that is one method call
--   on a receiver; a function field '' means the call node itself holds
--   the receiver and the method (Java). The arguments are the call's
--   `arguments` field.
-- - `augmented` `[statement kind, node kind, left field, right field,
--   plus operator, minus operator]`; a statement kind '' means the node
--   is the statement (Go).
-- - `inverse` `[first method, second method, arguments]`: `same` = the
--   second call carries the first's arguments, `none` = it carries
--   none.
module CE.Lang.CancelShapes (python, typescript, rust, go, c, lua, java, r) where

-- | The inverse method pairs every language with a `calls` row reads.
inverse :: String
inverse =
  "inverse = [\n\
  \  ['append', 'remove', 'same'], ['push', 'pop', 'none'], ['add', 'discard', 'same'],\n\
  \  ['add', 'remove', 'same'], ['insert', 'delete', 'same'], ['push_back', 'pop_back', 'none'],\n\
  \]\n"

-- | Python: `0` and `None` are false in a condition, as `False` is.
python :: String
python =
  "false_literals = [['false', ''], ['integer', '0'], ['none', '']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['boolean_operator', 'left', 'right', 'and']]\n\
  \guards = [\n\
  \  ['if_statement', 'condition', 'consequence'], ['elif_clause', 'condition', 'consequence'],\n\
  \  ['while_statement', 'condition', 'body'],\n\
  \]\n\
  \redefinition = true\n\
  \lists = ['module', 'block']\n\
  \decorators = ['decorated_definition']\n\
  \additive = [['binary_operator', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier']\n\
  \call_nodes = ['call']\n\
  \calls = [['expression_statement', 'call', 'function', 'attribute', 'object', 'attribute']]\n\
  \augmented = [['expression_statement', 'augmented_assignment', 'left', 'right', '+=', '-=']]\n"
    <> inverse

-- | TypeScript (and TSX): `0`, `null` and `undefined` are falsy, as
-- `false` is; an `else if` is an if_statement inside the else clause,
-- so the if row covers it.
typescript :: String
typescript =
  "false_literals = [['false', ''], ['number', '0'], ['null', ''], ['undefined', '']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['binary_expression', 'left', 'right', '&&']]\n\
  \guards = [['if_statement', 'condition', 'consequence'], ['while_statement', 'condition', 'body']]\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier', 'property_identifier']\n\
  \call_nodes = ['call_expression', 'new_expression']\n\
  \calls = [['expression_statement', 'call_expression', 'function', 'member_expression', 'object', 'property']]\n\
  \augmented = [['expression_statement', 'augmented_assignment_expression', 'left', 'right', '+=', '-=']]\n"
    <> inverse

-- | Rust: `false` is a boolean_literal spelt false; a method call is a
-- call_expression whose function is a field_expression.
rust :: String
rust =
  "false_literals = [['boolean_literal', 'false']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['binary_expression', 'left', 'right', '&&']]\n\
  \guards = [['if_expression', 'condition', 'consequence'], ['while_expression', 'condition', 'body']]\n\
  \jump_before_run = true\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier', 'field_identifier']\n\
  \call_nodes = ['call_expression', 'macro_invocation']\n\
  \calls = [['expression_statement', 'call_expression', 'function', 'field_expression', 'value', 'field']]\n\
  \augmented = [['expression_statement', 'compound_assignment_expr', 'left', 'right', '+=', '-=']]\n"
    <> inverse

-- | Go: `for cond {}` names no condition field. No `calls`: a slice
-- grows by the builtin `append(s, v)`, a function, and Go has no
-- receiver method that undoes it.
go :: String
go =
  "false_literals = [['false', '']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['binary_expression', 'left', 'right', '&&']]\n\
  \guards = [['if_statement', 'condition', 'consequence'], ['for_statement', '', 'body']]\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier', 'field_identifier']\n\
  \call_nodes = ['call_expression']\n\
  \augmented = [['', 'assignment_statement', 'left', 'right', '+=', '-=']]\n"

-- | C and C++: the number 0 is false in a condition and in `#if`, as are
-- `false` and the null pointer (`NULL` and `nullptr` parse as one `null`
-- kind); C++'s condition sits in a condition_clause. The `calls` row
-- reads a call through a field (a C++ method, or a C function pointer in
-- a struct).
c :: String
c =
  "false_literals = [['number_literal', '0'], ['false', ''], ['null', '']]\n\
  \groups = ['parenthesized_expression', 'condition_clause']\n\
  \conjunctions = [['binary_expression', 'left', 'right', '&&']]\n\
  \guards = [\n\
  \  ['if_statement', 'condition', 'consequence'], ['while_statement', 'condition', 'body'],\n\
  \  ['preproc_if', 'condition', ''], ['preproc_elif', 'condition', ''],\n\
  \]\n\
  \jump_before_run = true\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier', 'field_identifier']\n\
  \call_nodes = ['call_expression', 'new_expression']\n\
  \unevaluated = ['sizeof_expression', 'alignof_expression', 'decltype', 'noexcept']\n\
  \calls = [['expression_statement', 'call_expression', 'function', 'field_expression', 'argument', 'field']]\n\
  \augmented = [['expression_statement', 'assignment_expression', 'left', 'right', '+=', '-=']]\n"
    <> inverse

-- | Lua: `false` and `nil` are its only false values — `0` is true in
-- Lua, so no number row. No `calls` — `table.insert(t, v)` and
-- `table.remove(t)` take the table as an argument, not as a receiver;
-- no `augmented` — Lua has no augmented assignment.
lua :: String
lua =
  "false_literals = [['false', ''], ['nil', '']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['binary_expression', 'left', 'right', 'and']]\n\
  \guards = [\n\
  \  ['if_statement', 'condition', 'consequence'], ['elseif_statement', 'condition', 'consequence'],\n\
  \  ['while_statement', 'condition', 'body'],\n\
  \]\n\
  \redefinition = true\n\
  \lists = ['chunk', 'block']\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier']\n\
  \call_nodes = ['function_call']\n"

-- | Java: a method_invocation holds its receiver and name itself.
java :: String
java =
  "false_literals = [['false', '']]\n\
  \groups = ['parenthesized_expression']\n\
  \conjunctions = [['binary_expression', 'left', 'right', '&&']]\n\
  \guards = [['if_statement', 'condition', 'consequence'], ['while_statement', 'condition', 'body']]\n\
  \additive = [['binary_expression', 'left', 'right', '+', '-']]\n\
  \name_leaves = ['identifier']\n\
  \call_nodes = ['method_invocation', 'object_creation_expression']\n\
  \calls = [['expression_statement', 'method_invocation', '', '', 'object', 'name']]\n\
  \augmented = [['expression_statement', 'assignment_expression', 'left', 'right', '+=', '-=']]\n"
    <> inverse

-- | R: `FALSE` and the number `0` (a double, `float` in the grammar;
-- `0L` is spelt otherwise) are false in a condition; the operands are
-- `lhs` and `rhs`. No `calls` — R dispatches a generic on its first
-- argument, it has no receiver syntax; no `augmented` — R has no
-- augmented assignment.
r :: String
r =
  "false_literals = [['false', ''], ['float', '0']]\n\
  \conjunctions = [['binary_operator', 'lhs', 'rhs', '&&']]\n\
  \guards = [['if_statement', 'condition', 'consequence'], ['while_statement', 'condition', 'body']]\n\
  \redefinition = true\n\
  \lists = ['program', 'braced_expression']\n\
  \additive = [['binary_operator', 'lhs', 'rhs', '+', '-']]\n\
  \name_leaves = ['identifier']\n\
  \call_nodes = ['call']\n"
