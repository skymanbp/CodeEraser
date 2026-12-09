-- | Every sentence the PreToolUse guard speaks (plan v2.32 step 5;
-- the three budget kinds since the v2.35 guard lane, GD1),
-- transcribed byte for byte from cli/src/guard/say.rs (gone at 0446c274) (a `\` line
-- continuation there drops the next line's leading space), the
-- duplicate probe's match list (cli/src/guard/probe.rs `reason`) and
-- the tombstone place (cli/src/tombstone/mod.rs `Row::place`); the
-- cancel class's five sentences (plan v2.36 steps 5 and 6), one per
-- kind, each teaching the move that leaves nothing disabled behind.
module CE.Text.Guard (catalogue) where

import CE.Text (Catalogue, table)

catalogue :: Catalogue
catalogue =
  table
    "duplicate\tce: content for {} duplicates {} indexed region(s): {}. Reuse the existing implementation instead of re-writing it. Moving it? Trim the source region first: the probe verifies against the current tree, and the same write then passes.\tce：{} 的内容与 {} 处已索引区域重复：{}。请复用既有实现，而不是另写一份。若是在搬移？先删去源区域：探针以当前树为准校验，同一次写入随即通过。\n\
    \match\t{}:{}-{} ({} tokens)\t{}:{}-{}（{} 个记号）\n\
    \over_budget\tce: this write leaves {} at {} lines, past the hard budget of {} (plan §4.1). Split the file instead of growing it.{}\tce：这次写入会让 {} 达到 {} 行，越过 {} 行的硬预算（计划 §4.1）。请拆分文件，而不是继续让它长大。{}\n\
    \over_budget_cross\tce: this write takes {} from {} to {} lines, past the hard budget of {} (plan §4.1). Split the file instead of growing it.{}\tce：这次写入会让 {} 从 {} 行变成 {} 行，越过 {} 行的硬预算（计划 §4.1）。请拆分文件，而不是继续让它长大。{}\n\
    \over_budget_new\tce: this write creates {} at {} lines, past the hard budget of {} (plan §4.1). Split it into smaller files.{}\tce：这次写入会新建 {}，共 {} 行，越过 {} 行的硬预算（计划 §4.1）。请把它拆成更小的文件。{}\n\
    \over_budget_growth\tce: {} is already past the hard budget of {} at {} lines; this write grows it to {} (plan §4.1). A write that keeps or shrinks it passes: split it step by step.{}\tce：{} 已越过 {} 行的硬预算，现有 {} 行；这次写入会让它长到 {} 行（计划 §4.1）。不增加行数的写入可以通过：请一步步拆分它。{}\n\
    \graded_zone\tce: this write leaves {} at {} lines, {}‰ into the graded zone ({}..{}); `ce structure --split-candidates` prices its best seam.\tce：这次写入会让 {} 达到 {} 行，进入分级区 {}‰（{}..{}）；`ce structure --split-candidates` 会为它最好的那条切缝定价。\n\
    \tombstone_over\tce: this write leaves {} tombstone site(s), past the `[tombstone] budget` of {}: {}. A removed name must not survive as an absence label or an argument from absence — drop the label, or say what replaced it.\tce：这次写入留下 {} 处墓碑残留，越过 `[tombstone] budget` 的 {}：{}。被删的名字不该以「无 X」标签或缺席论证的形式留下——去掉标签，或写清替代物。\n\
    \tombstone_instructed\tce: this write leaves {} place(s) that write back a name you were asked in this session to {}: {}. Delete the sentence; do not write that the name is gone. If the name should stay, ask the user to mention it plainly in their next message (that revokes the instruction), or set `[tombstone] instructions = false`.\tce：这次写入留下 {} 处写回了本会话里要求{}的名字：{}。请删去这句话，不要写「这个名字已经没有了」。若这个名字应当保留，请让用户在下一条消息里直接提到它（这会撤销那条指令），或设置 `[tombstone] instructions = false`。\n\
    \cancel_commented\tce: this write leaves {} commented-out run(s) of code, past the `[cancel] budget` of {}: {}. Delete the code instead of commenting it out; git keeps the old version.\tce：这次写入留下 {} 段被注释掉的代码，越过 `[cancel] budget` 的 {}：{}。请直接删掉这段代码，不要把它注释掉；旧版本 git 里都有。\n\
    \cancel_switched\tce: this write leaves {} branch(es) switched off by a condition that is always false, or code after a jump that never runs, past the `[cancel] budget` of {}: {}. Delete the code that can no longer run instead of leaving it switched off; git keeps the old version.\tce：这次写入留下 {} 处被恒假条件关掉的分支、或跳转之后永远执行不到的代码，越过 `[cancel] budget` 的 {}：{}。请直接删掉这段执行不到的代码，不要留着把它关掉；旧版本 git 里都有。\n\
    \cancel_overridden\tce: this write leaves {} write(s) or definition(s) that a later one overrides before anything reads them, past the `[cancel] budget` of {}: {}. Delete the first write or definition instead of overriding it.\tce：这次写入留下 {} 处在被读取之前就被后一次写入或定义覆盖掉的写入或定义，越过 `[cancel] budget` 的 {}：{}。请删掉前一次写入或定义，不要再用后一次去覆盖它。\n\
    \cancel_inverse\tce: this write leaves {} pair(s) where one half undoes the other (a term added and subtracted, a call followed by its inverse), past the `[cancel] budget` of {}: {}. Delete both halves of the pair instead of undoing one with the other.\tce：这次写入留下 {} 对互相抵消的操作（同一项加了又减、一次调用紧跟着它的逆操作），越过 `[cancel] budget` 的 {}：{}。请把这一对的两半都删掉，不要用一半去抵消另一半。\n\
    \cancel_shell\tce: this write leaves {} unit(s) that keep their signature but no longer do their work, past the `[cancel] budget` of {}: {}. Delete the unit and its callers, or keep its body; do not leave a signature that does nothing.\tce：这次写入留下 {} 个只剩签名、不再做原来那件事的单元，越过 `[cancel] budget` 的 {}：{}。请删掉这个单元和它的调用方，或保留它的函数体；不要留下一个什么也不做的签名。\n\
    \cancel_place\t{}:{}\n\
    \instructed_remove\tremove\t删除\n\
    \instructed_avoid\tavoid\t回避\n\
    \instructed_both\tremove or avoid\t删除或回避\n\
    \place\t{}:{} {}\n\
    \flow_novel\tce: this write brings {} new dead-code finding(s) into {} (first: {} {} at line {}); `ce flow` lists them. Delete the dead code, or use what it computes.\tce：这次写入带来 {} 条新的函数内死代码发现，落在 {}（第一条：{} {}，第 {} 行）；`ce flow` 会列出全部。请删去死代码，或用上它算出的值。\n\
    \config_unreadable\t(ce.toml unreadable, guard degraded to observe: {})\t（ce.toml 不可读，守卫已降级为 observe：{}）\n\
    \drifted\t(ce.toml drifted from the fenced baseline: judged with the shipped budgets)\t（ce.toml 已偏离围栏基线：改按出厂预算判决）\n\
    \baseline_unreadable\t(the committed baseline is unreadable: judged with the shipped budgets)\t（提交在库的基线不可读：改按出厂预算判决）\n\
    \note\t {}"
