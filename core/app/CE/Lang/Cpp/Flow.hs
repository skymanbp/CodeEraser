-- | The C++-only flow rows (the flow-macro lane, rulings R2, R5 and R6):
-- composed into the C++ table after the family's text, never into C's.
module CE.Lang.Cpp.Flow where

flow :: String
flow =
  "jump_words = ['break', 'continue', 'return', 'goto', 'throw', 'co_return']\n\
  \jump_opaque = ['string_literal', 'char_literal', 'raw_string_literal', 'comment']\n\
  \# R2: a name in a template argument list that resolves to a variable\n\
  \# is a read (`tail<n>(x)` reads n).\n\
  \template_reads = [['template_argument_list', ['identifier', 'type_identifier']]]\n\
  \# R6: a pack expansion repeats its pattern — an expression loop.\n\
  \expression_loops = ['parameter_pack_expansion']\n\
  \# R5: only a declaration that shows a scalar type is judged; the `std`\n\
  \# names are the ones the grammar reads as primitive_type unqualified.\n\
  \scalars = {types = ['primitive_type', 'sized_type_specifier'], std = [\n\
  \  'size_t', 'ptrdiff_t', 'intptr_t', 'uintptr_t', 'nullptr_t', 'max_align_t',\n\
  \  'int8_t', 'int16_t', 'int32_t', 'int64_t', 'uint8_t', 'uint16_t', 'uint32_t', 'uint64_t',\n\
  \], pointers = ['pointer_declarator'], placeholder = [['placeholder_type_specifier', 'auto']],\n\
  \literals = ['number_literal', 'char_literal', 'true', 'false', 'null'],\n\
  \never = ['for_range_loop', 'catch_clause', 'structured_binding_declarator'], type = 'type', value = 'value'}\n"
