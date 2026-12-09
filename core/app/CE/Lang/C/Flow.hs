-- | The c flow table (plan v2.32 step 1),
-- transcribed from cli/src/flow/spec_c.rs at a378e78c; from this commit on
-- the core is the authority.
module CE.Lang.C.Flow where

flow :: String
flow =
  "[flow]\n\
  \# Flow tables for the C family (plan v2.31 step 4), beside the contract\n\
  \# in spec.rs. C and C++ read one text, FAMILY, and part only on the\n\
  \# noreturn names (§5.1 rule 3: C++ adds `std::exit`, `std::abort` and\n\
  \# `std::terminate`) — the one text both tables compose (CE.Lang).\n\
  \# FAMILY names C++-only constructs (try, lambdas, range-for, condition\n\
  \# clauses, references, default arguments, `and` / `or`): a C tree never\n\
  \# holds them, and the unit legs pin that exact list as absent from the\n\
  \# C grammar and present in the C++ one. Kinds are read off the round-3\n\
  \# probe transcripts of flow.c and flow.cpp.\n\
  \block_kinds = ['compound_statement']\n\
  \wrapper_kinds = ['expression_statement', 'attributed_statement', 'init_statement']\n\
  \# A lone `;` is an expression statement holding nothing (R11).\n\
  \empty_bare = ['expression_statement']\n\
  \if = {cond = 'condition', then = 'consequence', else = 'alternative'}\n\
  \else_kinds = [['else_clause', '*']]\n\
  \cond_wrappers = [['parenthesized_expression', '*', ''], ['condition_clause', 'value', 'initializer']]\n\
  \loops = [\n\
  \  {kind = 'for_statement', init = 'initializer', cond = 'condition', update = 'update', body = 'body'},\n\
  \  {kind = 'for_range_loop', target = 'declarator', iter = 'right', body = 'body'},\n\
  \  {kind = 'while_statement', cond = 'condition', body = 'body'},\n\
  \  {kind = 'do_statement', cond = 'condition', body = 'body', body_first = true},\n\
  \]\n\
  \switches = [{kind = 'switch_statement', subject = 'condition', arms = 'body'}]\n\
  \cases = [{kind = 'case_statement', default = {missing = 'value'}, fallthrough = 'always', value = 'value', body = '*'}]\n\
  \tries = [{kind = 'try_statement', body = 'body'}]\n\
  \catches = [{kind = 'catch_clause', param = 'parameters/@parameter_declaration/declarator', body = 'body'}]\n\
  \return_kinds = ['return_statement']\n\
  \throw_kinds = ['throw_statement']\n\
  \break_kinds = ['break_statement']\n\
  \continue_kinds = ['continue_statement']\n\
  \gotos = [['goto_statement', 'label']]\n\
  \labels = [['labeled_statement', 'label', '*']]\n\
  \noreturn_attrs = [['type_qualifier', '_Noreturn'], ['attribute_specifier', 'noreturn'], ['attribute', 'noreturn']]\n\
  \const_true = [['true', '']]\n\
  \const_false = [['false', '']]\n\
  \int_kinds = ['number_literal']\n\
  \dynamic_names = ['setjmp']\n\
  \dynamic_kinds = ['preproc_if', 'preproc_ifdef', 'preproc_elif', 'preproc_else', 'gnu_asm_expression']\n\
  \params = [['parameter_declaration', 'declarator'], ['optional_parameter_declaration', 'declarator']]\n\
  \decls = [\n\
  \  {kind = 'declaration', token = '=', binder = 'declarator', init = 'value'},\n\
  \  {kind = 'declaration', items = 'declarator', pair = 'init_declarator', binder = 'declarator', init = 'value', storage = '@storage_class_specifier'},\n\
  \]\n"

flow2 :: String
flow2 =
  "lasting_storage = ['static', 'extern']\n\
  \prototype_kinds = ['function_declarator']\n\
  \prototype_reads = ['type_identifier']\n\
  \pattern_kinds = ['structured_binding_declarator']\n\
  \binder_paths = [\n\
  \  ['pointer_declarator', 'declarator'], ['array_declarator', 'declarator'],\n\
  \  ['parenthesized_declarator', '*'], ['function_declarator', 'declarator'],\n\
  \  ['reference_declarator', '*'],\n\
  \]\n\
  \ident_kinds = ['identifier']\n\
  \name_positions = [['qualified_identifier', '.'], ['attribute', 'name'], ['attribute_specifier', '.']]\n\
  \member_write_bases = ['field_expression', 'subscript_expression', 'pointer_expression']\n\
  \assigns = [\n\
  \  {kind = 'assignment_expression', op = '=', left = 'left', right = 'right'},\n\
  \  {kind = 'assignment_expression', left = 'left', right = 'right', mode = 'readwrite'},\n\
  \]\n\
  \update_kinds = [['update_expression', 'argument']]\n\
  \# R13: an assignment and a prefix update yield the value stored; it is\n\
  \# read after the write unless an expression statement, a comma's left\n\
  \# operand or a for's init / update slot drops it.\n\
  \value_yields = [['assignment_expression', '', 'always'], ['update_expression', '', 'prefix']]\n\
  \value_flow = [\n\
  \  ['expression_statement', '*', 'drop'], ['init_statement', '*', 'drop'],\n\
  \  ['comma_expression', 'left', 'drop'], ['comma_expression', 'right', 'pass'],\n\
  \  ['parenthesized_expression', '*', 'pass'],\n\
  \  ['for_statement', 'initializer', 'drop'], ['for_statement', 'update', 'drop'],\n\
  \]\n\
  \conditional_ctx = [\n\
  \  ['binary_expression', 'right', ['&&', '||', 'and', 'or']],\n\
  \  ['conditional_expression', 'consequence', []], ['conditional_expression', 'alternative', []],\n\
  \]\n\
  \default_arg_fields = [['optional_parameter_declaration', 'default_value']]\n\
  \head_reads = ['field_initializer_list']\n\
  \capture_kinds = ['lambda_expression', 'function_definition']\n\
  \address_ops = [['pointer_expression', '&']]\n\
  \ref_binding_kinds = ['reference_declarator']\n\
  \# Jump macros (the flow-macro lane, F1 / F2): a definition of the file\n\
  \# whose body holds a jump word (the language's own row below) or names\n\
  \# another jump macro of the file makes every unit invoking it dynamic.\n\
  \# The body is the macro's raw text, read as tokens of this grammar.\n\
  \jump_macros = [['preproc_function_def', 'name', 'value'], ['preproc_def', 'name', 'value']]\n\
  \jump_sites = [['call_expression', 'function'], ['expression_statement', '@identifier']]\n\
  \# Macro-shaped arguments (R3): a call whose argument is or holds a\n\
  \# statement makes its unit dynamic; a variable written or updated in\n\
  \# its argument list is address-taken. Nested unit bodies are not read.\n\
  \macro_args = [['call_expression', 'arguments']]\n\
  \macro_arg_statements = [\n\
  \  'compound_statement', 'expression_statement', 'declaration', 'if_statement',\n\
  \  'switch_statement', 'case_statement', 'while_statement', 'do_statement', 'for_statement',\n\
  \  'return_statement', 'break_statement', 'continue_statement', 'goto_statement',\n\
  \  'labeled_statement', 'for_range_loop', 'try_statement', 'throw_statement',\n\
  \]\n\
  \# A GNU statement expression `({ ...; })` is statements in expression\n\
  \# position: the unit holding one (outside nested units) is dynamic (R15).\n\
  \statement_exprs = [['parenthesized_expression', '.']]\n\
  \# A macro's body may name a local of the unit naming the macro;\n\
  \# its own parameters are never one (R12).\n\
  \macro_params = [['preproc_function_def', 'parameters']]\n\
  \macro_locals = true\n"

-- | C's own rows: its jump words and the token kinds a macro body's
-- words are never read in. C++ states its own (CE.Lang.Cpp.Flow).
cOnly :: String
cOnly =
  "jump_words = ['break', 'continue', 'return', 'goto']\n\
  \jump_opaque = ['string_literal', 'char_literal', 'comment']\n"

noreturn :: String
noreturn =
  "# Rule 3's C names, the list left open: C++ adds its three `std::`\n\
  \# spellings (CE.Lang.Cpp `std`) before `close` ends it, so no name is written twice.\n\
  \noreturn = [\n\
  \  'exit', '_exit', '_Exit', 'abort', 'quick_exit', 'longjmp', 'siglongjmp',\n\
  \  '__builtin_unreachable', '__builtin_trap',\n"

close :: String
close =
  "]\n"
