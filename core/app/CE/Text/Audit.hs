-- | The Stop audit's and the git-hook faces' sentences (plan v2.32
-- step 5), transcribed byte for byte from cli/src/audit.rs (`reason`,
-- the gated mount's prefix), cli/src/audit/verdict.rs (a shown block),
-- cli/src/audit/tombstone.rs (`reason`, `subject`, `summary`,
-- `incomplete_note`, `sites_line`, the incomplete count),
-- cli/src/audit/precommit.rs (`staged_summary`, not a git repo) and
-- cli/src/audit/commitmsg.rs (the unreadable message); and the cancel
-- class's lines (plan v2.36 steps 5 and 6): one reason per kind, each teaching
-- the move that leaves nothing disabled behind, its summary and its
-- degraded line; and the Stop face's summary (plan v2.36 step 7). A
-- `\` line continuation there drops the next line's leading space.
module CE.Text.Audit (catalogue) where

import CE.Text (Catalogue, table)

catalogue :: Catalogue
catalogue =
  table
    "dup_reason\t{} leave {} duplicate block(s) touching changed files (net {} LOC): {} — {}\t{}留下 {} 个触及改动文件的重复块（净 {} 行）：{} — {}\n\
    \dup_tail_stop\tdeduplicate before stopping.\t停止前请先去重。\n\
    \dup_tail_git\tdeduplicate before committing.\t提交前请先去重。\n\
    \block\t{}:{}-{} <-> {}:{}-{} ({} tokens)\t{}:{}-{} <-> {}:{}-{}（{} 个记号）\n\
    \mount\t{}: {}\n\
    \tomb_reason\t{} leave {} tombstone site(s), past the `[tombstone] budget` of {}: {} — a removed name must not survive as an absence label or an argument from absence; drop the label, or say what replaced it.\t{}留下 {} 处墓碑残留，越过 `[tombstone] budget` 的 {}：{} — 被删的名字不该以「无 X」标签或缺席论证留下；去掉标签，或写清替代物。\n\
    \cancel_reason_commented\t{} leave {} commented-out run(s) of code, past the `[cancel] budget` of {}: {} — delete the code instead of commenting it out; git keeps the old version.\t{}留下 {} 段被注释掉的代码，越过 `[cancel] budget` 的 {}：{} — 请直接删掉这段代码，不要把它注释掉；旧版本 git 里都有。\n\
    \cancel_reason_switched\t{} leave {} branch(es) switched off by a condition that is always false, or code after a jump that never runs, past the `[cancel] budget` of {}: {} — delete the code that can no longer run instead of leaving it switched off; git keeps the old version.\t{}留下 {} 处被恒假条件关掉的分支、或跳转之后永远执行不到的代码，越过 `[cancel] budget` 的 {}：{} — 请直接删掉这段执行不到的代码，不要留着把它关掉；旧版本 git 里都有。\n\
    \cancel_reason_overridden\t{} leave {} write(s) or definition(s) that a later one overrides before anything reads them, past the `[cancel] budget` of {}: {} — delete the first write or definition instead of overriding it.\t{}留下 {} 处在被读取之前就被后一次写入或定义覆盖掉的写入或定义，越过 `[cancel] budget` 的 {}：{} — 请删掉前一次写入或定义，不要再用后一次去覆盖它。\n\
    \cancel_reason_inverse\t{} leave {} pair(s) where one half undoes the other (a term added and subtracted, a call followed by its inverse), past the `[cancel] budget` of {}: {} — delete both halves of the pair instead of undoing one with the other.\t{}留下 {} 对互相抵消的操作（同一项加了又减、一次调用紧跟着它的逆操作），越过 `[cancel] budget` 的 {}：{} — 请把这一对的两半都删掉，不要用一半去抵消另一半。\n\
    \cancel_reason_shell\t{} leave {} unit(s) that keep their signature but no longer do their work, past the `[cancel] budget` of {}: {} — delete the unit and its callers, or keep its body; do not leave a signature that does nothing.\t{}留下 {} 个只剩签名、不再做原来那件事的单元，越过 `[cancel] budget` 的 {}：{} — 请删掉这个单元和它的调用方，或保留它的函数体；不要留下一个什么也不做的签名。\n\
    \cancel_sites\tce {}: {} cancel site(s) — {} commented / {} switched / {} overridden / {} inverse / {} shell: {} (tier {}; see .ce/observe.ndjson)\tce {}：{} 处禁用残留 — 注释掉 {} / 恒假开关 {} / 覆盖 {} / 抵消 {} / 空壳 {}：{}（档位 {}；详见 .ce/observe.ndjson）\n\
    \stop_summary\tce audit: {} write(s) probed since the last stop, {} refused; at this stop {}, {} tombstone site(s), {} cancel site(s) (see .ce/observe.ndjson)\tce audit：上次停止以来探测写入 {} 次、拒写 {} 次；本次停止时{}、墓碑残留 {} 处、禁用残留 {} 处（详见 .ce/observe.ndjson）\n\
    \dup_new\t{} duplicate block(s) the change brought against HEAD\t这次改动相对 HEAD 新引入的重复块 {} 个\n\
    \dup_bound\t{} duplicate block(s), every convicted one (counting the newly introduced ones passed its work bound)\t被判定的重复块 {} 个，全部计入（数新引入的块超过了工作量上限）\n\
    \dup_unread\t{} duplicate block(s), every convicted one (the newly introduced ones could not be counted)\t被判定的重复块 {} 个，全部计入（新引入的块数不出来）\n\
    \cancel_degraded\tce {}: cancel verdict unavailable (DEGRADED: {})\tce {}：禁用残留判决不可用（已降级：{}）\n\
    \cancel_place\t{}:{}\n\
    \subject_stop\tce audit: this session's edits\tce audit：本会话的编辑\n\
    \subject_precommit\tce precommit: the staged changes\tce precommit：暂存的改动\n\
    \subject_commitmsg\tce commitmsg: the staged changes and the message\tce commitmsg：暂存的改动与提交说明\n\
    \place\t{}:{} {}\n\
    \tomb_degraded\tce {}: tombstone verdict unavailable (DEGRADED: {})\tce {}：墓碑残留判决不可用（已降级：{}）\n\
    \sites\tce {}: {} tombstone site(s) — {} label / {} prose over {} erased name(s): {} (tier {}; see .ce/observe.ndjson)\tce {}：{} 处墓碑残留 — 标签 {} / 散文 {}，涉及 {} 个被删名字：{}（档位 {}；详见 .ce/observe.ndjson）\n\
    \instructed\tce {}: {} tombstone site(s) write back a name the instruction asks to {}: {} — a warning, not enforced: delete the sentence, and do not write that the name is gone.\tce {}：{} 处墓碑残留写回了指令要求{}的名字：{} — 仅为警告，不作强制：请删去这句话，不要写「这个名字已经没有了」。\n\
    \instructed_remove\tremove\t删除\n\
    \instructed_avoid\tavoid\t回避\n\
    \instructed_both\tremove or avoid\t删除或回避\n\
    \incomplete\t (measurement incomplete: {}; not enforced)\t（度量不完整：{}；不作强制）\n\
    \unread\t{} pair(s) unread, {} with a bounded diff\t{} 对未读、{} 对 diff 有界\n\
    \not_git\tce {}: not a git repo (skipped)\tce {}：不是 git 仓库（跳过）\n\
    \staged_degraded\tce {}: {} staged file(s), net {} LOC — duplicate verdict unavailable (DEGRADED: duplicate check skipped)\tce {}：{} 个暂存文件，净 {} 行 — 重复判决不可用（已降级：重复检查已跳过）\n\
    \staged\tce {}: {} staged file(s), net {} LOC, no touched duplicates\tce {}：{} 个暂存文件，净 {} 行，未触及重复块\n\
    \unreadable\tce commitmsg: cannot read {} (absent, binary or past READ_CAP)\tce commitmsg：读不了 {}（不存在、二进制或超过 READ_CAP）"
