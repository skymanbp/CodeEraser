-- | The prose definition tables (plan v2.32 step 1),
-- transcribed from cli/src/tombstone/vocab.rs, cli/src/docdup/spec.rs at
-- a378e78c; from this commit on the core is the authority.
module CE.Lang.Common.Prose where

tombstone :: String
tombstone =
  "[tombstone]\n\
  \# V₀ — absence words that are never names (lower-cased; the wide\n\
  \# four verbatim).\n\
  \negations = [\n\
  \  'no', 'not', 'non', 'none', 'null', 'nil', 'nan', 'noop', 'nop', 'nonzero', 'nonnull',\n\
  \  'notnull', 'nostd', 'notfound', 'notimplemented', 'nosuch', 'without', 'unless',\n\
  \  'never', 'false', 'off', 'disabled', 'empty', 'void', 'unset', 'missing', 'absent', '无',\n\
  \  '非', '否', '空',\n\
  \]\n\
  \# Reserved words of the judged code languages (Python, TypeScript, Rust, Go,\n\
  \# Haskell, C / C++, Java, Lua, R), sorted, lower-cased: a name made of\n\
  \# these alone is syntax, not a name.\n\
  \keywords = [\n\
  \  'abstract', 'alignas', 'alignof', 'and', 'any', 'asm', 'assert', 'async', 'auto',\n\
  \  'await', 'become', 'bitand', 'bitor', 'bool', 'boolean', 'box', 'break', 'byte', 'case',\n\
  \  'catch', 'chan', 'char', 'class', 'compl', 'concept', 'const', 'consteval', 'constexpr',\n\
  \  'constinit', 'constructor', 'continue', 'crate', 'data', 'debugger', 'declare',\n\
  \  'decltype', 'def', 'default', 'defer', 'del', 'delete', 'deriving', 'do', 'double',\n\
  \  'dyn', 'elif', 'else', 'elseif', 'end', 'enum', 'except', 'explicit', 'export',\n\
  \  'extends', 'extern', 'fallthrough', 'final', 'finally', 'float', 'fn', 'for', 'forall',\n\
  \  'foreign', 'friend', 'from', 'func', 'function', 'get', 'global', 'go', 'goto',\n\
  \  'hiding', 'if', 'impl', 'implements', 'import', 'in', 'inf', 'infix', 'infixl',\n\
  \  'infixr', 'inline', 'instance', 'instanceof', 'int', 'interface', 'iota', 'is', 'keyof',\n\
  \  'lambda', 'let', 'local', 'long', 'loop', 'macro', 'map', 'match', 'mod', 'module',\n\
  \  'move', 'mut', 'mutable', 'na', 'namespace', 'native', 'new', 'newtype', 'next',\n\
  \  'noexcept', 'nonlocal', 'nullptr', 'number', 'object', 'of', 'operator', 'or',\n\
  \  'package', 'pass', 'private', 'protected', 'pub', 'public', 'qualified', 'raise',\n\
  \  'range', 'readonly', 'ref', 'register', 'repeat', 'require', 'requires', 'restrict',\n\
  \  'return', 'select', 'self', 'set', 'short', 'signed', 'sizeof', 'static', 'strictfp',\n\
  \  'string', 'struct', 'super', 'switch', 'symbol', 'synchronized', 'template', 'then',\n\
  \  'this', 'throw', 'throws', 'trait', 'transient', 'true', 'try', 'type', 'typedef',\n\
  \  'typeid', 'typename', 'typeof', 'undefined', 'union', 'unique', 'unknown', 'unsafe',\n\
  \  'unsigned', 'until', 'use', 'using', 'var', 'virtual', 'volatile', 'where', 'while',\n\
  \  'with', 'xor', 'yield',\n\
  \]\n\
  \# English absence frames: a prefix binds the words after it, a\n\
  \# suffix the words before it.\n\
  \en_prefix = [\n\
  \  'no', 'not', 'non', 'without', 'sans', 'minus',\n\
  \]\n\
  \en_suffix = [\n\
  \  'free', 'less', 'removed', 'dropped', 'gone',\n\
  \]\n\
  \# Chinese absence frames, read inside one run (`无东坡肉`) or as a\n\
  \# word before an ASCII name (`无cache`).\n\
  \zh_prefix = [\n\
  \  '无', '非', '不含', '不带', '没有', '去掉', '去', '免', '已删',\n\
  \]\n"

tombstone2 :: String
tombstone2 =
  "zh_suffix = [\n\
  \  '已删', '已移除', '已去掉', '不再有',\n\
  \]\n\
  \# Retrospective marks a prose segment carries: lower-cased English\n\
  \# phrases matched at word boundaries, Chinese by substring.\n\
  \marks_en = [\n\
  \  'no longer', 'previously', 'formerly', 'used to', 'we removed', 'was removed',\n\
  \  'has been removed', 'is no longer needed', 'is not needed here', 'is unnecessary',\n\
  \  'there is no need to', 'deliberately omitted', 'intentionally absent',\n\
  \  'rather than adding',\n\
  \]\n\
  \marks_zh = [\n\
  \  '不再', '此前', '原先', '曾经', '已去掉', '已删除', '已移除', '不需要', '没有必要', '无需', '故意不', '刻意不加', '之所以不',\n\
  \]\n\
  \# English function words: a window holding one straddles a phrase\n\
  \# boundary (`the_pre`, `budget_is`, `self_and_nth` — sentence-shaped\n\
  \# test names cut into windows) and is no name. Read only through\n\
  \# `vocabulary` (and the test that walks every table).\n\
  \stop_en = [\n\
  \  'a', 'an', 'the', 'is', 'are', 'was', 'were', 'be', 'been', 'being', 'am', 'of', 'to',\n\
  \  'in', 'on', 'at', 'by', 'for', 'with', 'as', 'it', 'its', 'this', 'that', 'these',\n\
  \  'those', 'than', 'then', 'and', 'or', 'but', 'so', 'if', 'do', 'does', 'did', 'has',\n\
  \  'have', 'had', 'from', 'into', 'onto', 'over', 'under', 'up', 'down', 'out', 'off',\n\
  \  'all', 'any', 'each', 'per', 'via', 'vs', 'we', 'you', 'they', 'our', 'your', 'their',\n\
  \  'my', 'me', 'us', 'him', 'her', 'his', 'who', 'what', 'which', 'when', 'where', 'why',\n\
  \  'how', 'here', 'there', 'also', 'only', 'just', 'very', 'still', 'yet', 'too', 'both',\n\
  \  'either', 'neither', 'such', 'same', 'other', 'another', 'should', 'would', 'could',\n\
  \  'can', 'may', 'might', 'must', 'will', 'shall',\n\
  \]\n\
  \# Fewest chars an ASCII name has (`ab` is a preposition, not a name).\n\
  \min_ascii_name = 3\n\
  \# Fewest chars a wide (CJK) name has.\n\
  \min_wide_name = 2\n\
  \# Widest window of adjacent words one spelling covers.\n\
  \join_max = 3\n\
  \# Bracket pairs (ASCII and full-width) that make a frame `bracketed`.\n\
  \open = ['(', '（', '[', '【']\n\
  \close = [')', '）', ']', '】']\n"

-- | The instruction reading's vocabulary (plan v2.36 step 2, booklet
-- residue-track.md §4.1–§4.3): the remove, avoid and keep frames, the
-- particles a bound Chinese phrase sheds, the quote pairs, the generic
-- floors, the two caps, the object marker, the list joiners and the
-- clause breaks. Every English phrase is read through the
-- word cut (`don't` is `don`, `t`); the Chinese forms match inside a
-- wide run.
tombstone3 :: String
tombstone3 =
  "# Instruction frames: a remove verb binds what follows it.\n\
  \remove_en = ['remove', 'delete', 'drop', 'strip', 'get rid of']\n\
  \remove_zh = ['去掉', '删掉', '删除', '移除', '拿掉']\n\
  \# An avoid frame is a negation immediately followed by a verb.\n\
  \avoid_neg_en = [\"don't\", 'do not', 'never', 'no more']\n\
  \avoid_verb_en = ['write', 'add', 'mention', 'include', 'use', 'say']\n\
  \# An avoid frame is read only when it opens its clause (plan v2.36\n\
  \# step 4): scanning back from it, past filler words only (these, and\n\
  \# in Chinese `zh_lead` too), the scan reaches the sentence start, a\n\
  \# clause break, or a coordinating word, which opens a clause of its own.\n\
  \avoid_lead_en = ['please', 'just', 'absolutely', 'really', 'also']\n\
  \avoid_lead_zh = ['你们', '你', '咱们', '咱', '我们', '请', '千万', '一定']\n\
  \avoid_coord_en = ['and', 'but', 'or', 'then', 'so', 'plus']\n\
  \avoid_coord_zh = ['并且', '而且', '并', '且', '同时', '然后', '另外', '也']\n\
  \avoid_neg_zh = ['不要', '别', '不许', '禁止']\n\
  \avoid_verb_zh = ['写', '加', '提', '用', '说', '出现']\n\
  \# A negation followed by one of these keeps what follows (`don't\n\
  \# delete X` preserves X): such a sentence yields no name.\n\
  \keep_verb_en = ['delete', 'remove', 'change', 'touch', 'break']\n\
  \keep_verb_zh = ['删', '改', '动', '碰']\n\
  \# Stripped from the head and the tail of a bound wide phrase.\n\
  \zh_lead = ['把', '将', '了', '掉']\n\
  \zh_tail = ['了', '的', '吧']\n\
  \# Quote pairs, by position: a quoted span binds whole.\n\
  \quote_open = ['\"', \"'\", '`', '“', '‘', '「', '『', '《']\n\
  \quote_close = ['\"', \"'\", '`', '”', '’', '」', '』', '》']\n\
  \# A plain phrase in a repository with no declared unit binds only\n\
  \# when it is this many words, or one wide run of this many chars.\n\
  \min_generic_words = 2\n\
  \min_generic_wide = 4\n\
  \# Chars of a prompt read (the rest is not read) and names per line.\n\
  \instruct_char_cap = 16384\n\
  \instruct_name_cap = 64\n\
  \# The object marker: what a remove verb takes stands between it and\n\
  \# the verb (`把 X 删掉`).\n\
  \zh_object = ['把', '将']\n\
  \# Joiners between the bound items of a list.\n\
  \zh_join = ['和', '及', '与', '或', '跟', '以及', '还有']\n\
  \# Clause breaks (chars, read like `quote_open`): a walk does not\n\
  \# cross one once it has bound or skipped a plain word.\n\
  \clause = [',', ';', ':', '，', '；', '：']\n"

-- | The [tombstone] table's fourth part (plan v2.36 steps 3 and 4): the
-- instruction's lifetime and binding shapes, the negation reach of an
-- instructed prose row and the prompt's sentence cap.
tombstone4 :: String
tombstone4 =
  "# An instruction binds the prompt that gave it and this many prompts\n\
  \# after it (plan v2.36 step 3, the lifetime).\n\
  \instruct_live_prompts = 2\n\
  \# The shapes whose names bind (1 quoted | 2 ident | 4 declared): a\n\
  \# name admitted only by the generic floors (8) binds nothing.\n\
  \instruct_bind_shapes = 7\n\
  \# An instructed prose row's second evidence: a negation or absence\n\
  \# form within this many words of a bound name, no clause break\n\
  \# between (plan v2.36 step 4).\n\
  \neg_reach = 2\n\
  \# A prompt of more sentences than this is no instruction: it yields\n\
  \# no frame, no keep sentence and no revocation.\n\
  \instruct_prompt_sentences = 12\n"

-- | The [tombstone] table's last part (the plan v2.36 step-4 follow-up):
-- the place words, the list joiners after a clause break, the pre-verb
-- words and the head nouns of an item phrase.
tombstone5 :: String
tombstone5 =
  "# A place is no name (plan v2.36 step 4 follow-up): an English word of\n\
  \# `place_en` ends a listing walk and, before any item, marks the next\n\
  \# item as a place; a wide run ending with a `zh_place` entry is a place\n\
  \# word, and an item it precedes, or one a `zh_locative` entry follows\n\
  \# (then nothing, `的`, pre-verb words or a remove form), is a place.\n\
  \place_en = ['from', 'in', 'inside', 'within', 'at', 'on', 'under', 'out']\n\
  \zh_place = ['从']\n\
  \zh_locative = ['里面', '当中', '里', '中', '内', '上']\n\
  \# After a clause break an item continues a list only when its next\n\
  \# word is one of these (or an item, a joiner, a place, the end).\n\
  \list_join_en = ['and', 'or', 'plus', 'too']\n\
  \# Words between a remove form's object and the form (`把 X 给删掉`):\n\
  \# shed from the tail of the text before the form as alternative\n\
  \# readings, admitted only when declared; a form whose text sheds to\n\
  \# nothing (or to a locative) stands alone.\n\
  \zh_pre_verb = [\n\
  \  '全都', '全部', '统统', '直接', '一并', '给', '都', '全', '先', '就', '也', '再',\n\
  \]\n\
  \# An item's head noun is part of the item phrase (`the foo helper`):\n\
  \# right after an item it passes and never ends a list. English matches\n\
  \# an entry or the entry plus `s`; Chinese a run that is an entry, or an\n\
  \# entry and one `zh_join` entry (`函数和`).\n\
  \head_noun_en = [\n\
  \  'helper', 'function', 'method', 'flag', 'option', 'field', 'parameter', 'param',\n\
  \  'argument', 'arg', 'variable', 'constant', 'class', 'struct', 'type', 'module', 'file',\n\
  \  'test', 'check', 'key', 'setting', 'config', 'hook', 'command', 'column', 'table', 'rule',\n\
  \  'branch', 'import', 'macro', 'trait', 'enum', 'property', 'attribute', 'endpoint',\n\
  \  'handler', 'wrapper', 'script', 'step', 'entry', 'comment', 'call', 'switch', 'toggle',\n\
  \  'knob', 'label', 'alias', 'shim', 'stub', 'feature', 'dependency', 'package', 'crate',\n\
  \  'plugin', 'component', 'button', 'page', 'code', 'logic',\n\
  \]\n\
  \zh_head_noun = [\n\
  \  '函数', '方法', '开关', '选项', '字段', '参数', '变量', '常量', '结构体', '类型', '模块',\n\
  \  '文件', '测试', '检查', '配置', '钩子', '命令', '规则', '分支', '导入', '属性', '接口',\n\
  \  '脚本', '步骤', '条目', '注释', '调用', '逻辑', '代码', '按钮', '页面', '标签', '别名',\n\
  \  '功能', '依赖', '插件', '组件',\n\
  \]\n"

docdup :: String
docdup =
  "[docdup]\n\
  \# License-header markers (design vol.2 §5.2). Any one on any line of\n\
  \# the first comment block inside the head window exempts the block.\n\
  \license_markers = [\n\
  \  'SPDX-License-Identifier', 'Licensed under the Apache License', 'Copyright (c)',\n\
  \  'Permission is hereby granted', 'MIT License',\n\
  \]\n\
  \# Structured-docstring skeleton line prefixes (plan\n\
  \# :79 \"template rows\", stripped line-level from comment/docstring\n\
  \# segments): the Google/Sphinx/NumPy/JSDoc section vocabulary, not\n\
  \# prose, and since plan v2.30 step 5 the Javadoc / Doxygen / roxygen /\n\
  \# LDoc tags (booklet §9) — `@return` covers `@returns` and `@throw`\n\
  \# covers `@throws` (a prefix), `@exception` is Javadoc's synonym, and\n\
  \# a Doxygen command reads the same under `\\` as under `@`.\n\
  \skeleton_prefixes = [\n\
  \  'Args:', 'Arguments:', 'Returns:', 'Raises:', 'Yields:', 'Parameters', 'Attributes:',\n\
  \  'Example:', 'Examples:', 'Note:', ':param ', ':return', ':rtype', '@param', '@return',\n\
  \  '@throw', '@brief', '@see', '@since', '@author', '@version', '@exception', '@tparam',\n\
  \  '@treturn', '@usage', '@examples', '@export', '@importFrom', '@rdname', '@details',\n\
  \  '@inheritParams', '@describeIn', \"\\\\brief\", \"\\\\details\", \"\\\\param\", \"\\\\tparam\",\n\
  \  \"\\\\return\", \"\\\\throw\", \"\\\\exception\", \"\\\\see\", \"\\\\since\", \"\\\\author\", \"\\\\version\",\n\
  \]\n\
  \# The inline exemption marker (plan :79-80). Without a ` -- <why>`\n\
  \# tail it exempts NOTHING — a bare marker is a violation, ledgered.\n\
  \allow_marker = 'ce:allow(docdup)'\n\
  \# Segment kinds as frozen position codes (the wire.rs edge-code\n\
  \# discipline: reordering is a DOCDUP_REV bump; `html_text` — a block\n\
  \# element's prose, docdup/html.rs — appended at rev 6, plan v2.30\n\
  \# step 5; `text_para` — a plain-text file's paragraph, segments.rs\n\
  \# text_paragraphs — at rev 8, step 5b-8).\n\
  \kind_names = [\n\
  \  'md_para', 'comment_block', 'docstring', 'html_text', 'text_para',\n\
  \]\n"
