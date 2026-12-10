# contracts/ — 契约版本化机制（M0 冻结机制，内容 M4 定稿 1.0.0）

> 依据 DEVELOPMENT_PLAN.md §7.1 与评审 B1：M0 只冻结**版本化机制**，
> IR/判决 schema 的**内容**在 M4 随真实需求定稿为 1.0（2026-08-11，
> wire 形状与 0.2.0 一致的声明性定稿）。**2.0.0**（M5-1c-iii，
> 2026-08-12）：rem/add 条目携第三元素 = trim 后 alnum 宽度，喂
> Cost.anchorFloor 的站点锚地板——请求形状破坏性变更，按 §2 升 major。

> **以下按版本倒序（最新在前），至 7.2.0 止；7.1.0–6.0.0 已于 2026-11-11 逐字节迁入 [VERSIONING-ARCHIVE-6.0-7.1.md](VERSIONING-ARCHIVE-6.0-7.1.md)（守卫车道的 9.1.0 同版加性段落下后正册读 747 行，判决车道的三条同版注记再进来就过 750 行硬线），5.1.0–3.0.0 已于 2026-10-06 逐字节迁入 [VERSIONING-ARCHIVE-3.0-5.1.md](VERSIONING-ARCHIVE-3.0-5.1.md)（算法轨 W6 的 9.0.0 同版加性段落下后正册读 751 行），2.15.0–2.33.0 已于 2026-10-01 逐字节迁入 [VERSIONING-ARCHIVE-2.15-2.33.md](VERSIONING-ARCHIVE-2.15-2.33.md)（正册离 `ce scan` 的 750 行硬线只剩 5 行），2.1.0–2.14.0 的最初顺序段已于 2026-09-29 迁入 [VERSIONING-ARCHIVE-2.1-2.14.md](VERSIONING-ARCHIVE-2.1-2.14.md)，2.0.0 仍在上方导语段。**
> **10.2.0**（加性 minor，计划书 v2.36 步 5 与步 6 抵消式改动的五种 kind，2026-12-08；设计册 `docs/reference/residue-track.md` §5；随 1.11.0 发布，2026-12-10）：新族 `cancel/1`（`CE.Cancel` / `CE.Cancel.Cost`）。请求的行 `[kind,tokens,old,new,extra]`，kind 收 0 `commented`、1 `switched`、2 `overridden`、3 `inverse`、4 `shell`，范围外按名拒；各 kind 的列约束按名拒（注释行至少对上一行、单行 token 不超过整段；空壳行的 `extra` 位 0..7、参数行 `old = new = 1` 且不带抛出位、函数体行不带固定签名位且改动后至多一句；kind 1–3 的 `extra` 只能是 0 或 1，开关行至少一行保留行，覆盖行 `old = 1`，抵消行 `old + new = 2`）；旋钮码 0 = 预算，缺席 = 不求值。应答 `sites`（升序行下标）、`over` 与计数 `rows` 加五种 kind 各自的计数；超过 `cancelRowCap` = 65536 行答完整的降级应答、不判不放。请求与应答的壳与 `tombstone/2` 共用 `CE.Wire.Budget`。定义包每个语言文档多一张 `cancel` 表（kind 0 与 4 的 `inert_string` / `stub_statements` / `fixed_signature` / `constructors` 在 `CE.Lang.Cancel`，kind 1–3 的形状行与互逆对表在 `CE.Lang.CancelShapes`；不是 flow 规则，不进 flow 表），包摘要随之变。`guard` 文档多两张可选表 `cancel_say`（`[kind,sites,budget,fence,first,shown]`，每个有站点的 kind 一行，句子排在 `say` 各行之后）与 `cancel_places`（`[i,line]`，文件走 `places` 的范围与 `place_file` 引用）；`audit` 文档多可选行 `cancel`（`[state,sites,commented,switched,overridden,inverse,shell,budget,tier,over,unread,bounded]`）、可选表 `cancel_places`（`[i,line,kind]`）与引用 `cancel_error`，deny 档、`over`、度量完整三者同真才拒；不带这些表的请求即原来的请求。golden：全部应答行的 `proto` 改为 10.2.0（`handshake/wire-errors` 两条错误句里回显的 server 版本同改），`handshake/hello-ok` 的握手请求随 server 走 10.2.0、能力表多 `cancel/1`、`tablesDigest` 变，`tables/golden` 的应答另变 `digest` 并多 `cancel`，新文件 `cancel/golden` 七对；其余请求行仍锚在 10.0.0。同版 `flow/1` 的语句行 `flags` 由五位变六位（计划书 v2.36 步 7 后续，设计册 `docs/reference/analysis-track.md` §5.1 第 17 条）：位 5 `synthetic` 标降表自造、不代表自己源码文本的语句，核从一条不可达段的两端剪掉这样的语句、剪空的段不报；六位之外按名拒（`flags outside six bits`，此前 `flags outside five bits`）。不带位 5 的请求答法不变；golden 的请求行都不带它，计数不动。同版计划书 v2.36 步 7（出声，2026-12-09，加性）：`cancel/1` 旋钮码 1..5 = kind 0..4 的档位（0 observe、1 warn、2 ask、3 deny；关着的 kind 不度量、不送码），范围外按名拒（`tier knob outside 0..3`），应答多 `overWarn` 与 `overDeny`——预算按档位组比，deny 组的站点越过预算 `overDeny`、warn 及以上组的越过 `overWarn`，observe 与没送码的 kind 只进 `over`；回显的旋钮表在预算后带上各档位码。定义包多 `factory`（`CE.Cancel.Factory`：墓碑类与 cancel 各 kind 的出厂档位与预算，cancel 的 kind 名唯一一份），Lua 的 `cancel` 表多 `empty_body_absent`（空单元没有 `body` 字段，读作零句；其余判决文法逐个用 `scripts/tsprobe` 探过、都留着空块结点），包摘要随之变；`audit` 文档多可选行 `cancel_tiers`（`[五个 kind 的档位码（4 = 关）, overWarn, overDeny]`，带它时 cancel 腿按 `overDeny` 拒）与 `stop`（Stop 面的小结 `[探测写入, 拒写, 重复块, 重复块的含义]`：含义 0 = 这次改动相对 HEAD 新引入的块数，1 = 全部判定块、因为新引入计数超过了工作量上限，2 = 全部判定块、因为新引入计数读不到；别的宽度、含义出 0..2 按名拒，小结句按含义换说法），Stop 面的行另带 warn 档的判决与小结。golden：`cancel/golden` 第 6 对的未知旋钮码改用 6、新增两对（档位组、档位码越界），`tables/golden` 与 `handshake/hello-ok` 随包摘要重写。同版 `audit/1` 加可选表 `counts`（计划书 v2.36 步 7，Stop 审计重复块的新引入度量）：每个审计行一对 `[head,now]`——块的记号串在相对 HEAD 改动过的那部分树里 HEAD 时与现在各出现几次；带它时应答在 `dups` 旁多 `novel`（升序行下标，`CE.Audit.Cost.novelRow`：行被判定且 `now > head`）与计数 `novel`，超过 `auditBlockCap` 的降级应答 `novel` 为空；契约按名拒（`counts: not a table of [head,now] rows`、`counts: <n> rows for <m> audit rows`、`count <k>: malformed count (need [head,now])`、`count <k>: negative count`）。不带这张表的请求答法逐字节不变；CLI 只在第一次请求判出至少一个块时，对判出的行另发一次带表的请求。golden：`audit/golden` 追加四对（id 5–8），既有各行不动。

> **10.1.0**（加性 minor，计划书 v2.36 步 2 指令读取，2026-12-06；设计册 `docs/reference/residue-track.md` §4.1–§4.3；没有单独发布过，并在 10.2.0 里随 1.11.0 发布）：定义包 `tables/1` 的 `tombstone` 表多十九键（`CE.Lang.Common.Prose` `tombstone3`）——删除框 `remove_en` / `remove_zh`；回避框 `avoid_neg_en` / `avoid_verb_en` / `avoid_neg_zh` / `avoid_verb_zh`（否定词紧跟动词）；保留框 `keep_verb_en` / `keep_verb_zh`（否定词后跟这些词的句子保留其后的名字、不出名字）；绑定的中文短语去掉的首尾虚词 `zh_lead` / `zh_tail`；按位置配对的引号 `quote_open` / `quote_close`；仓库没有已声明单元时普通短语的两个下限 `min_generic_words` = 2、`min_generic_wide` = 4；读取上限 `instruct_char_cap` = 16384（提示读到的字符数）与 `instruct_name_cap` = 64（每行名字数）；中文宾语标记 `zh_object`（`把` / `将`：删除动词的对象站在它与动词之间）；列表连接词 `zh_join`；分句符 `clause`（字符，读法同 `quote_open`：读取在越过它之前停下）。同版墓碑族升 `tombstone/2`（计划书 v2.36 步 3，设计册 §4.3–§4.4）：一份请求的行只有一种宽度——三列 `[kind,marks,names]` 照旧读、照旧答，五列 `[kind,marks,names,negs,source]` 多两列（`negs` ≥ 0；`source` 位掩码 1 擦除 / 2 会话 / 4 删除指令 / 8 回避指令，0..15；`names` 为 0 当且仅当 `source` 为 0），混宽、掩码越界、两者不一致都按名拒；五列请求的应答多 `instructed`（只由指令成立的站点，`sites` 的升序子列）、`overInstructed` 与计数 `instructed` / `avoidBare`，`over` 仍只数擦除站点；`tombstone` 表多两键 `instruct_live_prompts` = 2、`instruct_bind_shapes` = 7。其余各族的形状与读法不变，包摘要随之变。golden：全部应答行的 `proto` 改为 10.1.0（`handshake/wire-errors` 两条错误句里回显的 server 版本同改），`handshake/hello-ok` 的握手请求随 server 走 10.1.0、应答的 `tablesDigest` 也变，`tables/golden` 的应答另变 `digest` 与 `tombstone`，`handshake/hello-ok` 的能力表 `tombstone/1` 改 `tombstone/2`，`tombstone/golden` 原有六对逐字节不变、另加七对五列行；其余请求行仍锚在 10.0.0。

> **10.0.0**（破坏性 major，评分改为范围律，车道 v235_score，2026-11-12；方法学册 05、计划书 v2.35 评分修正案）：`verdict/1` 的分数改读
> 「被某条发现点名的行占全部行的比例」：score = ⌊scale·(1 − k·E/L)⌋，每文件 E_f = min(行数, max(点名行 T, 行数 − S, 变动超额))。请求必带四张表，缺任何一张按名拒绝
> （「extent: contSpans, dupSpans, refLines and proseLines ride on every request」）：`contSpans` `[[文件, 起行, 止行]]` 与 `continuous` 逐行对齐（宇宙外的行文件为 −1，非函数行起止为 0）、
> `dupSpans` `[[文件, 起行, 止行, 种类]]` 每个已核实对的两侧成员（同文件对也算，种类 0 / 1 克隆、2 文档重复）、`refLines` `[[源文件, 目标文件, 行]]` 每条判过的弧（含自弧，
> 循环地板 ≤ 1 才计）、`proseLines` `[[文件, 行数]]` 纯散文文件的行数（无尺寸项）；各表的范围、升序与「宇宙内每个文件恰有尺寸行或散文行之一」由 `CE.Verdict.ExtentRows` 按名拒绝。
> 应答加性 `extent` `{tenths, lines}`：`tenths` = E 乘十后四舍五入（half up），一个整数，至多为 `lines` 的十倍，由核在 E 精确的那一处算出；精确的 E 不出核（它的约分分母是各函数 c 与各文件改写行数的最小公倍数，没有 64 位上界），`tenths` > 10·`lines` 的应答测量侧按名拒绝；`axes` 每行改为该轴自己的行占比 ⌊scale·E(该轴)/L⌋（不加权、不乘 k）。
> 不再读：9.x 的密度定律（各轴 v/(v+n) 与机会表）、`docOwners`（9.1.0 未发布）、2B 的 `trial` 键——三者在请求里出现也被忽略，不判。
> 旋钮码不改号退役：ceilings 码 3（`sizePMax`）与 thresholds 码 0（`deadIndegCeil`）按名拒绝，其余码保持原号；定义包 `limits.score_defaults` 由 17 键变 15 键（去 `sizePMax` 与 `deadIndegCeil`）。
> ce.toml 的 `[score] size_penalty_max` 与 `[score] dead_indeg_ceil` 在加载时按名拒绝（「ce.toml [score] <键>: retired in 1.10.0 (the score no longer reads it); remove the key」）；
> 拆分建议的 P_max 成为核常量（结构旋钮 14 照旧在线上，与 15–18 同）。文档：`ce.check-report` 0.6.0 加性 `extent` `{tenths, lines}`（请求行 `[tenths, lines]`，
> 与应答同形；`tenths` > 10·`lines` 按名拒绝），每个读者都读这同一个形。趋势表的可比性键不另加定律标记：戳里本就带 `proto<版本>`，
> 同一协议版本下定律不会变。golden：全部 request 行随 major 重锚到 10.0.0；`handshake/wire-errors` 第 3 对的 major 偏斜探针改为按 server 的 major 加一派生
> （今日 11.0.0，应答为错误），不再是字面量——9.x 时字面量 `10.0.0` 到 10.0.0 变成了 server 自己的版本、那一对成了 `fourclass.result`。其余各族逐字节同旧，只动 proto。
> 同版加性（车道 v235_licence 第 4C 部分，2026-11-12；方法学册 06 §2 `also` 段；10.0.0 未发布，同版不另升版号）：答案是另一个文件的已确认段的 Markdown / HTML 站点也引用那个文件——`resolve/1` 的 `also` 多一行 `[站点下标, 那个文件, 答案的级]`（`CE.Resolve.Answer.holderOf`），段仍是答案；链接页自己的段、未确认的片段、未用的引用定义不出行。无新键，`results` 每行与 hello 不变；golden `resolve/golden` 只有 `also` 键多出这几行。

> 同版加性（车道 v235_licence 第 5A、5B 部分，2026-11-13；计划书横幅 v2.35 死文件修正案；10.0.0 未发布，同版不另升版号）：`graph/1` 的判决应答多四键、恒在——`roots` = `[[结点]]`（按结点升序，每个根一行）、`under` = `[[依附, 根]]`（升序、每对一行）、`states` = `[[结点, 状态]]`（每个无引用文件恰一行，与 `dead` 同序；每个文件的状态只在这里说一次；状态码 0 untold / 1 standing / 2 orphaned / 3 born，表在 `CE.Graph.Cost.rootStates`）与 `blocked` = `[结点]`（被拦的文件，升序，可以是依附）；依附对的工作量超过 `CE.Graph.Cost.underCap`（131072）时 `under` 为 `[]` 并多一键 `underDropped: true`（`unmentionedDropped` 的形状：表丢弃、根照答）；降级应答四键皆为空表。定义在 `CE.Graph.Roots`：入口集不可达的文件 f 是根，当且仅当每个经保留路径支撑它的死文件也被它支撑。请求加性三键（第 5B 部分，皆可缺省）：`entities` = `[[结点, 实体号]]`（每个文件结点恰一行、按结点升序，实体号是测量侧给该文件尺寸行的同一个 u64 路径键，不得重复）；`deadPoint` = `{files, dead}`（已提交基线记下的比较点：当日图里每个文件的实体号与其中无引用的那些，各自严格升序、`dead` ⊆ `files`，须与 `entities` 同来）；`deadBlock` = 掩码（位 0 orphaned、位 1 born，表在 `CE.Graph.Cost.blockStates`，别的位按名拒绝）。每个无引用文件（根与依附一样）的状态由比较点定（`CE.Graph.Point`）：没有比较点为 untold，实体号在 `dead` 里为 standing，在 `files` 里不在 `dead` 里为 orphaned，不在 `files` 里为 born；状态的位在掩码里的无引用文件构成集合 M，被拦的是 M 的根（`CE.Graph.Roots` 的根律以 M 代替死集、同一凝聚图），门通过当且仅当 M 为空（非空的有限 M 必有根）；有掩码而无比较点时应答多 `blockUnanswered: true`、什么也不拦；`entities` 来了的判决应答多 `deadNow` = `{files, dead}`（今日的比较点，下一份基线原样记下）。**`fail` 的含义改为「有文件被拦」**（此前是「有文件级死判决」）；不带三键的请求 `blocked` 为 `[]`、`fail` 为假。读者逐一扫过：测量侧只有 `graph::deadcode::reply::consume` 读这一位（缺键按版本偏斜拒绝，门的边界核对它等于「降级或有被拦」），它填的 `Report.fail` 在 cli、测试与 GUI 里无人读；退出码走文档的 `exit.fail`，不读这一位。`verdict/1` 请求加性两键：`deadPoint`（今日的点，原样回到 `newBaseline.deadPoint`）与 `deadAdded` = `[实体号]`（被拦的文件，严格升序、⊆ `deadPoint.dead`，须与 `deadPoint` 同来），带上时应答 `ratchet.deadAdded` 原样回显、失败条件表末尾多 `dead_added`（check 文档的失败名码表随之为 0..6 七个条件、7 为降级）；权重轴 4（死文件）成为选用轴：请求不点名就按 0 计、回显 `[4, 0]`，定义包 `limits.score_opt_in` = `[4]`；「weights: every axis zeroed」改按生效的权重表判（行、选用轴的 0、默认权重三者合成的那一张，与计分和回显同一个 `effWeight`）：七行皆 0、或六行皆 0 而轴 4 未点名，都按名拒绝。`document/1` 的 deadcode 请求多可选项（第 5A 部分 `roots` [结点]、`under`、`underDropped`；第 5B 部分 `states` `[结点, 状态]`（每个死行一行、同序）、`blocked`、`blockMask`、`compared`、`unanswered`），带上时文档 `ce.deadcode-report` 0.5.0 的行多 `root` / `under`，每行（根与依附）多 `state` 与（有门时）`blocking`，counts 多 `roots` / `dependents` 与四个状态计数（数文件），有门时顶层多 `gate` `{block, comparison, blocked, answered}`；check 请求多可选 `deadAdded` 与 `weights`（生效的权重表 `[[轴, 权重]]`，测量侧只在判过的应答上送），带上时 `ce.check-report` 0.6.0 的 `ratchet` 加性多 `deadAdded`、顶层加性多 `weights`；不带时其余字节同旧。golden：`graph/golden` 原有请求零改动，15 条判决应答多 `roots` / `under`（第 5A 部分）与 `blocked: []`（第 5B 部分，其中 12 条 `fail` 由真变假）、新增 11 对（id 28–38）；门改读每个无引用文件的状态之后，19 条判决应答多 `states`、其中 16 条的 `roots` 改为一列，id 28 的 `blocked` 由 `[2,3]` 变为 `[1,2,3]`（存量根下失去引用的依附被拦）；`verdict/golden` 原有请求零改动，13 条应答的权重回显轴 4 由 1 变 0（其中 1 条——id 2——带死文件，分数 176 → 647）、新增 6 对（id 18–23）；`document/golden` 原有请求零改动，新增 15 对（第 5A 部分 id 598–601，第 5B 部分 id 602–612；门改读每个无引用文件的状态之后，其中 8 条请求改送 `states`、新增 id 613 一对：被拦的依附），第 5B 部分动了 10 条原有应答（6 条 deadcode `--check` 不再因列出的文件失败、1 条拒绝句的失败码范围 0..6 → 0..7、3 条 check 首行轴 4 的标签由 dead 改为 unreferenced / 无引用）。deadcode 控制台改说「无引用」并先列根，根行只在有文件随它无引用时印那个计数；定义包随之变：`tables/golden` 一对、`handshake/hello-ok` 一对（只动 `tablesDigest`）。

> 同版加性（发版前修补，2026-11-14；10.0.0 未发布，同版不另升版号）：`erase/1` 的 reason 多第 8 位 `linked_section`（`CE.Erase.Cost.judgeLinked`），请求加性可选表 `linked` = `[[行, 链接数]]`——只列被链接的 class 1 行（链接数 = 落在该段所在小节的、带片段的链接站点数，≥ 1），行严格升序；行形、越界、非文档行、链接数小于 1、不升序各按名拒绝；`judgeRow` 判为可擦而链接数不为 0 的行答 `[false, 8]`，其余行逐字节同旧；`erase/golden` 加第 16 对。`document/1` 的 erase 请求多三张出处表、恒在、每个候选恰一行——`provDead` `[候选, 判决 1..4, why 0..1]`、`provDoc` `[候选, 孪生路径, 起行, 止行, J 分子, J 分母, 逐字词数, 链接数]`、`provTwin` `[候选, 孪生路径, 起行, 止行, token 数]`，覆盖的单元走按行引用 `unit`；文档每行加性多 `from`（族与它的事实；英文句 `provenance` 不变），`ce.erase-plan` 0.4.0 → 0.5.0；控制台建议行括号里的出处由核按控制台语言从这些事实写出（目录行 `prov_dead` / `prov_doc` / `prov_linked` / `prov_twin`，中英同表）；`document/golden` 第 95–100 对的请求带上三张表、应答重生成。`tables/1` 的 `flags` 多八键（`CE.Lang.Common.PathForms`）：`runner_tests`（测试运行器按文档自己发现的文件名形，死代码角色与提及类别共读这一张）、`test_dirs_role`、`test_dirs_word`、`cargo_dirs`、`cargo_files`、`doc_names`、`doc_dirs`、`ambient_suffixes`；测量侧的 erase 类名 / 理由名两张表与这几张 Rust 字面量表删除、改读包；`tables/golden` 与 `handshake/hello-ok` 随 `tablesDigest` 重生成。`resolve/1` 形状不变、两处读法改：Haskell 依赖级不再排除导入者自己的包（build-depends 写了自己包名的组件看得见本包库的公开模块），Markdown 链接的目标是 `?` 与 `#` 之前的部分（索引里的查询只存一个 `?`）。同批清理（发版前）：定义包 `limits` 去掉六个没有读者的键（`candidates` 的 `sig_cap` / `print_cap` / `near_cap`、`docdup.doc_corpus_cap`、`similar` 的 `similar_cap` / `rank_cap`；核自己的检查照读那几个常量），加 `trend_defaults` = `{min_points, decline_floor_micro}`（`CE.Trend.Cost` 旋钮表的两个默认值，测量侧的趋势默认改读它）与 `similar.term_cap` = 96（共现视图每个单元计入的词项上限，原是测量侧常量）；每个语言的 `scan` 表多 `test_prefixes`（Go 为 `Test` / `Benchmark` / `Example` / `Fuzz`，即 Go `testing` 包文档的四个函数族，其余语言为空表），命名量测改读它；扫描文档目录项的 `conditions` 与擦除轨迹的日志路径和记录 schema 本就在包里，测量侧改读包、包字节不因此变。`tables/golden` 与 `handshake/hello-ok` 随 `tablesDigest` 重生成。

> **10.0.0 同版加性**（T3 冷路径，车道 v235_coldpath，2026-11-12；方法学册 02 T3 段；10.0.0 未发布，同版加性不另升版号）：线上只多两样——定义包 `limits` 的两键，与 clone 应答两个计数的读法；`bags/1` 的请求与应答形状不变（测量侧按新键把一次刷新切成几次问）。两键——
> `clone.work_cap`（2,097,152 = 2^21，`CE.Clone.Cost.workCap`）：一条 clone 请求里各对 n1·n2 之和的上限，过了答一份完整的降级应答（与 `pair_cap` 同路）；测量侧 `lockstep::by_work` 按它与 `pair_cap` 顺序切块，一对单独过它就单独成块（一对至多 `unitNodeCap`² = 65,536，按构造在线内）。
> `caps.bags_bytes`（2,097,152 = 2^21，`CE.Similar.Bags.Contract.bagsAskBytes`）：一次 `bags/1` 请求按它计划的字节数——计划线不是拒绝线，单个文件过它照样单独成一次请求、照样被回答。
> 限值对象 `clone` 改成两半写（`cloneJudgment` 判决所依：TSED 两数与 `min_unit_nodes`；`clonePlan` 一条请求的计划线：`unit_node_cap`、`pair_cap`、`work_cap`），键与字节不变。
> clone 应答两个计数改义，形状不变：判决前多一道下界（标签序列编辑距离，`CE.Clone.Sequence`，后序与先序两种标签序列），过了三道下界的对只在克隆带内求距离（`CE.Clone.Within`，带宽 k = 较大一棵树的克隆上限 `cloneCeiling`）；
> 距离过 k 的对不出分数行。所以 `prefiltered` = 三道下界之一判定、或带内距离过上限的对，`judged` = 出分数行的对，分数行全是克隆（十二个对拍语料上 `judged` 等于克隆对数）。哪些对是克隆不变，同十二个语料与两个仓根上 `ce check` 与 `ce join` 的文档逐字节同前。
> hello 的 `tablesDigest` 随两键变。golden：`tables/golden` 与各族 hello 的摘要重生成；`clone/golden` 第 8 对（chain3 对 fork3，ted 2、上限 0）改答 prefiltered（judged 0、`scores` 空）。

> **10.0.0 同版加性**（T1/T2 的选择进核，车道 v235_imports，2026-11-12；方法学册 01 §6；10.0.0 未发布，同版加性不另升版号）：新能力 `cover/1`（类型 `cover`）——哪些已核实的 token 段进报告由核的覆盖规则 C_t 定（`CE.Dedup.Cover`、`CE.Dedup.Cover.Rule`），测量侧的行包含筛（`dominant`）删除。
> 请求 `minTokens`（t，报告门槛，≥ 1）、`minDistinct`（d，多样性地板，≥ 0，0 = 地板关）与 `runs` `[[fileA, fileB, a0, b0, len, distinct]]`：文件码按路径秩，按 (fileA, fileB, a0, b0) 严格升序，两个 token 偏移、段长与段内互异 token 数。
> 规则按文件对判：先多样类 D（distinct ≥ d）再低多样类 Lo，类内按 len 降序、a0、b0 升序；每个文件一份已覆盖 token 区间（同文件对共用一份），一段在两侧各自的未覆盖 token 数里取大者 ≥ t 才保留，保留的段两侧都并入覆盖；
> D 的保留段报告、Lo 的保留段抑制（计数不报告），其余丢弃。应答 `reported` / `suppressed` / `dropped` 三张行下标表（各自严格升序，合起来每行恰一次）、`counts` `{rows, reported, suppressed, dropped}` 与 t、d 的回显，测量侧严格读，任何不符按名拒绝为线上偏斜。
> 契约拒绝逐条按名：行数过上限、`minTokens` 小于 1、`minDistinct` 为负、行形不是六个整数、负元素、fileA 在 fileB 之后、len 小于 1、distinct 不在 1..len、同文件段自己重叠（a0 + len > b0）、表不严格升序。
> 上限 `limits.caps.cover_rows` 262,144 = 2^18 行（`CE.Dedup.Cost.coverRowCap`）：文件对之间互相独立，测量侧在对与对之间切请求、答案逐段拼接即精确，一对从不切开，单独一对过上限按名拒绝整次运行而不静默丢弃；量过的最大单次段集（zod，19,134 段）是它的 7 %，一行至多约 60 字节，满额请求约 16 MB，远在协议行内。
> 过上限是测量侧的计划错误，不是降级判决，故不答降级应答。无旋钮：t 与 d 是这次运行的事实。hello 能力表加 `cover/1`；定义包 `limits.caps` 加 `cover_rows`、各语言 `[scan] import_kinds` / `loads` 表随导入族扩展（Haskell 一行为 `['import', 'header']`：模块头与它的导出表），`tablesDigest` 随之变。
> golden：新文件 `cover/golden`（四对，含一条拒绝与一对 d = 0）；`tables/golden` 与各族 hello 的摘要随定义包重生成，别的应答不动。

> **10.0.0 同版收窄**（清理车道 v235_cleanup2，2026-11-12；10.0.0 未发布，同版不另升版号）：`verdict/1` 请求的 `pos` 行由六个数 `[u, indeg, outdeg, sccId, sccSize, reachIn]` 改为五个数 `[u, indeg, sccId, sccSize, reachIn]`——判决族从不读出度（候选、循环轴与范围律读别的列），测量侧不再送它（`score::pos_rows`）；六个数的行按名拒绝 `pos <i>: malformed row (need 5 fields)`。`graph/1` 应答的 `pos` 行与 `join/1` 的行不变。golden：`verdict/golden` 两条请求行的 `pos` 去掉第三列，应答由 regen 腿重答。

> **9.1.0 同版加性**（工具约定入口，车道 v235_licence 第 4A 部分，2026-11-12；方法学册 06 角色表 role 10；9.1.0 未发布，同上不另升版号）：`graph/1` 节点行的角色列加第 10 位——工具约定（测量侧 `ROLE_CONVENTION = 1 << 10`，`cli/src/graph/deadcode/convention.rs` 按定义包读路径），
> 核 `CE.Graph.Cost.roleBits` 加第十一行 `(10, 1)`，落在入口位；请求不带该位时判决逐字节同前。定义包 `flags` 加 `entry_conventions`（死文件考题第一代过关的八条工具约定与仓根 `init.lua`，每行一个名字与一个位置：`basename` / `under` / `exact`），hello 的 `tablesDigest` 随之变。
> golden：`tables/golden` 的定义包与各族 hello 的摘要随定义包重生成，别的应答不动。

> **9.1.0 同版加性**（重复写入类的搬移工序，v2.35 守卫车道，2026-11-10；方法学册 11 重复写入段；9.1.0 未发布，同上不另升版号）：新能力 `relocate/1`——
> 不是新家族，是重复写入类的一道工序（与 `candidates/1` 等前段同列，不计进家族数）。请求 `rows` `[[occHead, occNow]]`：探针的每条匹配一行，钩子在 HEAD 与写入留下的那棵树里
> 数出那段 token 的出现次数（`occNow` 含这次写入自己的一份，为 0 按名拒绝；负数按名拒绝；行数上限 `CE.Relocate.Cost.relocateRowCap` 4,096，超了答一份完整的降级应答、一行都不信用）；
> 应答 `relocated`（`occNow ≤ occHead` 的行下标，严格升序）、`all`（每一行都是搬移）与 `counts.rows`。钩子只在 `all` 为真时放行这次写入。golden：新文件
> `relocate/golden`（三对），其余各族只动 hello 的能力表。

> **9.1.0**（Python 导入够到 CPython 执行的模块，加性 minor，车道 v235_pyimport，2026-11-09；方法学册 06 Python 行）：请求加性 `py.names` `[[站点下标, [名字…]]]`——
> 每个 Python `import_from` 站点导入的名字（严格升序、名字非空，别的站点带名字按名拒绝）；应答加性 `also` `[[站点下标, 路径, 级]]`（按 (站点, 路径) 严格升序）：
> 站点答案之外 CPython 还执行的文件——点分路径上每级祖先包的 `__init__.py`、作为子模块存在的名字（先包后模块、每个根都试、两根都中两条都出）、相对导入者自己
> 所在的连续包链（`CE.Resolve.PyAlso`）；从不重复站点自己的文件或答案，未中的名字与缺席的 `__init__.py` 不出行也不进台账。`results` 每行与别的族逐字节不变；
> 定义包的站点表加 `names` 来源（hello 的 `tablesDigest` 随之变）。golden：`resolve/golden` 加第 22 对，既有各对的应答多一个 `also` 键（第 1 对的 Python 站点得出行），其余只动 proto。
> 同版加性（车道 v235_graphtrust，2026-11-10；方法学册 06 §1–§4）：定义包 `store.site_kinds` 末尾加第 24 种 `dynamic`，调用站点表每行加 `computed`（目标参数不是字面量时开的站点种类：Lua `require` / `dofile` / `loadfile`、R `source` / `library` / `requireNamespace` / `loadNamespace`、Python `importlib.import_module` / `__import__`、TS `require` / `import()`），核在任何一级之前把 `dynamic` 站点答成 `Unresolved(Dynamic)`；Python 与 TS 的字面量参数开普通 `import` 站点。请求加性 `py.all` `[[路径, [名字…], 不透明]]`——每个走查到的、写到 `__all__` 的 `__init__.py`：字面量绑定与编辑（`=` / `+=` / `.extend` / `.append`）列出的名字，以及是否有一处不是字面量（按路径严格升序；路径须是走查到的 `__init__.py`、名字非空，否则按名拒绝）。
> 应答加性 `opaque` `[站点下标…]`——答案为某包 `__init__.py`、且它的 `__all__` 不透明的星号导入站点：字面量名字照出 `also` 行，站点多记一条未解析台账行；`entries` `[路径…]`——package.json 的 `main` / `module` / `types` / `bin` / `exports` 叶子（`*` 模式匹配每个走查文件、无文件答的 `.js` 目标取 TS 孪生）与根 `pyproject.toml` 的 `[project.scripts]` / `[project.gui-scripts]` / `[project.entry-points.*]` 模块，测量侧给入口角色；Cargo `[[example]]` / `[[test]]` / `[[bench]]` 的 `path` 进 `crates`。golden：`resolve/golden` 加第 23 对（星号导入 + 不透明 `__all__`、`dynamic` 站点、pyproject 脚本入口），既有各对的应答多 `opaque` / `entries` 两键，tables 与 hello 的摘要随站点表变，其余只动 proto。erase/1：计划超过 `limits.caps.erase_rows` 时测量侧按路径分批送（同一路径的行不跨批）；同版加性（车道 v235_licence）reason 第 7 位 `reachable_by_name`——class 2 / 3 过了其余每道关的行不再可擦（整文件类没有可擦结局），`kept` 闭包随之去掉「可擦整文件行占有其路径」与 licence 排序（够不着的规则），erase golden 的应答随之重生成。
> 同版加性（车道 v235_verdicts V2，方法学册 05 轴 3 行）：`verdict/1` 的 `sim` 表身份由 `(u, v)` 改为 `(u, v, kind)`——同一对文件被几个家族判过就各一行，
> 此前按名拒绝的「一对两种」请求现在有效（同一 `(u, v, kind)` 两行仍拒）；join 候选每对一行，取该对的第一行（种类最强：0 > 1 > 2）。请求加性 `docOwners`
> （拥有至少一个存活 docdup 段的文件下标，严格升序）：在场时轴 3 的机会集是它，且契约按名拒绝端点不在其中的 kind 2 行（`docdup endpoint owns no segment`）
> 与端点不是代码文件（无 pos 行或在 `docFiles` 里）的 kind ≤ 1 行（`clone endpoint is not a code file`），两轴因此按契约是子集轴；缺席 = 9.0.0 的读法逐字节不变。
> 同版加宽（车道 v235_verdicts V7，方法学册 16 错误表）：`query/1` 应答的程序错误码 1..9 加两个——10 = 规则头拼的是事实谓词（指在头的记号上），
> 11 = 程序谓词的元数超过 `arityCap`（16，指在该原子上）；`ce query` / `ce rules` 文档请求（`document/1`）的 `errors` 码域随之 1..11。测量侧读 1..11、此前读 1..9：两侧随同一个发布走，
> 旧 ce 对新核遇到 10 / 11 按 `wire skew` 拒，故这一条放宽只在 ce 与核同版时成立（ce 与核本就成对发出）；不含这两种错误的程序应答逐字节不变。
> 同版收紧（车道 v235_verdicts V8，方法学册 16 / 17 / 09）：三条按名拒绝的契约缺口，只拒畸形请求，测量侧从不发出——`query/1` 的谓词码与变量号
> ≥ 2^31（`token value past 2^31`，此前 `[0, 2^64+5]` 绕回谓词 5）、表键不小于 `idbFloor` 的十进制（此前 `read :: Int` 把 `18446744073709551617` 绕成表 1）；
> `flow/1` 的语句父结点不在前序路径上（`parent not on the pre-order path`，此前只查「父在前」，晚出的兄弟可挂到已闭合的子树下）。判决变化两条：
> try 自身视作在体内首条语句之前抛出（入口状态到达各 catch），不可达语句里声明的局部量只报不可达、不再另报 unused。
> **9.0.0**（`resolve/1` 改以文本过线，major，计划 v2.33 算法轨 W2-text 阶段 A，2026-10-04；设计册 `docs/reference/algorithm-track.md` §3 第一条、§6 W2a′ 行与 §11 第 43–49 条）：
> 请求退役 `segs`、`vocab`、`affixes`、`dirs` 四个键，定义包的 `resolve {words, affixes}` 改为 `resolve {configs}`（测量侧要读的配置文件名：`go.mod`，阶段 B 起加 `DESCRIPTION`）——
> 带旧键的请求不再被读懂，按 §2 升 major：8.x 的 ce 对 9.0.0 的核、9.0.0 的 ce 对 8.x 的核，都在握手处按 major 不符拒绝。新请求全是文本：`files` = 走查到的路径
> （严格升序）、`origins` = 站点所在而走查未收的文件（升序、不得与 `files` 相交）、`sites` 每行 `[lang, kind, from, spec]`（`from` 是 `files ++ origins` 的下标，`spec` 是检测器
> 给出的说明符原文）、`config.searchRoots`（`[graph.search_roots]` 原表）、`py.pyproject`（根 `pyproject.toml` 解码后的文档，读不到或不是 TOML 为 null）、
> `lua.templates` `[[目录, 后缀]]`、`go.mods` `[[路径, 原文]]`、`c {root, dbs, json, flags, responses, includes}`（根的绝对路径原文、clangd 三探名找到的库
> `[目录, 探名码, 路径]`、每个 JSON 库解码后的行〔不是数组为 null〕、每个 `compile_flags.txt` 的原文、核点名过的响应文件原文、每个 C 族文件的 include 列表）。
> go.mod 的读法、`pyproject.toml` 的键、编译数据库的命令行拆分（GNU / JSON / Windows 三种分词、MSVC 判定）、旗标链与响应文件展开都在核
> （`CE.Resolve.{Go,Py,Cmdline,Flags,CompDb,CIndex}`）；TOML 与 JSON 的解码、读文件、探库留在 Rust。应答：`results` 每站点 `[rung, outcome, target, reason]`
> 的 `target` 改为路径原文、`forced` 改为 `[[单元路径, 头文件路径]]`、`counts {files, resolved, sites}`；加性 `wanted`（展开读到而请求没带的响应文件——
> 此时 `results` 与 `forced` 为空，测量侧读来补进 `c.responses` 再问一次）与 `responses`（每个 JSON 库的展开读过的响应文件，索引键的输入）。
> cap 改按字符计：`files` / `origins` / 说明符 / 配置原文每个字符一分、每行一分，文档按编码长度，合计 > 268,435,456 → 具名降级 `resolve_too_large`。
> 请求键 `inspect` 只给差分门用（`CE.Resolve.Inspect` 直接答核内各读法，应答加 `inspected`），产品从不送。请求锚（§3）重锚到 9.0.0；
> 全部 golden 由 `fixture_contract::regen` 机器重写，除 proto 与 hello 的 `tablesDigest` 外只动两处：`resolve/golden` 六对按文本形重写
> （Python / Lua / Go / C 各一对、编译数据库带响应文件与强制包含一对、一对按名拒绝），`tables` 第 2 对的 `resolve` 键；
> `handshake/wire-errors` 的三条请求随 major 改拼（未知类型与退役键两条到 9.0.0、跨 major 那条到 10.0.0）。daemon 协议（2.3.0）不动。
> **9.0.0 同版加性**（R 阶梯进核，W2-text 阶段 B，2026-10-04；设计册 §6 W2b 行与 §11 第 50–53 条；9.0.0 未发布，按 7.2.0 的同版加性先例不另升版号）：
> `sites` 的语言加 R（码 20，站点种类 `source` / `library`）；请求加性 `r.descriptions` `[[路径, 原文]]`——走查到的每个 R 包 `DESCRIPTION`，按字节读、有损 UTF-8 解码，
> 读不到的不带；定义包的 `resolve.configs` 加 `DESCRIPTION`（hello 的 `tablesDigest` 随之变）。应答加性 `packages` `[[包目录, [代码文件…]]]`：每个读得出包名的
> `DESCRIPTION` 的目录与它的代码（`Collate` 列出的 `R/` 文件，否则 `R/` 下直属的 R 文件），即 `ce deadcode` 的声明目标与包结点展开的成员；降级应答为空表。
> `inspect` 加 `description`。golden：`resolve/golden` 加第 7 对（R），其余只动 hello 的 `tablesDigest` 与 `tables` 第 2 对的 `configs`。
> **9.0.0 同版加性**（Java 阶梯进核，W2-text 阶段 C，2026-10-05；设计册 §6 W2b 行与 §11 第 54–57 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 Java（码 18，站点种类 `import` / `import_star` / `type_ref`），Java 的站点行多带第五列行号 `[lang, kind, from, spec, line]`（核按行找头部读到的那条 import
> 与包着站点的类型），缺行号的 Java 站点按名拒绝；请求加性 `java.headers` `[[路径, 包, [import…], [type…]]]`——走查读到的每个 Java 文件头，按路径严格升序，
> import = `[名字, star, static, 行]`，type = `[名字, [父类型…], [成员类型…], 首行, 末行]`；JDK 名表仍是定义包的 `ladder.java`，不另带，`tablesDigest` 不动。
> golden：`resolve/golden` 加第 8 对（Java 十五个站点：R1–R3 每一级、包目录、JDK 的 External、站外、本单元与没有阶梯的种类）与第 9 对（缺行号的 Java 站点按名拒绝），其余 golden 不动。
> **9.0.0 同版加性**（Haskell 阶梯进核，W2-text 阶段 D，2026-10-05；设计册 §6 W2b 行与 §11 第 58–62 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 Haskell（码 6，站点种类 `import`）；请求加性 `hs.cabals` `[[路径, 原文]]`——走查到的每个 `.cabal`，按 UTF-8 读、读不到的不带，按路径严格升序；
> 定义包的 `resolve.configs` 加 `*.cabal`（开头的 `*` 读作文件名后缀；hello 的 `tablesDigest` 随之变），GHC 的 boot 包表仍是定义包的 `ladder.hs.boot`。
> 请求加性 `hs.owners` `[[文件, cabal 路径]]`（按文件升序；文件须在走查里、cabal 须在 `hs.cabals` 里，否则按名拒绝 `hs.owner i: its file is not walked or its cabal not carried`）。
> 应答加性 `mains`（所带每个 cabal 的 `main-is` 接在它那一节的每个源根上、在走查里的文件，升序并集）与 `private`（`hs.owners` 里被各自 cabal 留作包内私有的文件：
> cabal 没有库节，或文件在任一节源根下拼出的模块在 `other-modules` 而不在任何 `exposed-modules`）；降级应答两者为空表。`inspect` 加 `cabal`。golden：`resolve/golden` 加第 10 对
> （Haskell 八个站点：源根、R2 依赖包、包限定 import、boot 包的 External、不在 boot 表的模块与不像模块名的说明符，带入口与包内私有）与第 11 对（`hs.owners` 指向没带的 cabal，按名拒绝），
> hello 的 `tablesDigest` 与 `tables` 第 2 对的 `configs` 随之变，其余 golden 不动。
> **9.0.0 同版加性**（TypeScript / TSX 阶梯进核，W2-text 阶段 E，2026-10-05；设计册 §6 W2b 行与 §11 第 63–67 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 TypeScript（码 1）与 TSX（码 2，站点种类 `import`）；请求加性 `ts.packages`（走查到的每个 `package.json` 的路径，严格升序：第四级的成员）、
> `ts.chains`（要问 extends 链的 tsconfig 路径，严格升序）与 `ts.facts` `[[op, a, b, 答, 原文 | null]]`——核问过的盘上事实：op 0 = 路径 a 的原文（答 0 不是文件、
> 1 是文件但读不成 UTF-8、2 带原文），op 1 = 路径 a 是不是文件，op 2 = `a/node_modules/b` 是不是目录（答 0 / 1）；同一问题带两次按名拒绝 `ts.fact i: asked twice`，
> 问法或答越界按名拒绝。测量侧首问只带每个走查到的 `package.json` 与 `tsconfig.json` 的原文。应答加性 `tsWanted` `[[op, a, b]]`——某个 TS 站点或某条链还缺的事实
> （此时 `results` 与 `forced` 为空，测量侧读来补进 `ts.facts` 再问一次，同 `wanted`；核把一级之内互不依赖的事实一次问齐）与 `tsReached` `[[tsconfig, [路径…]]]`——
> `ts.chains` 里每份 tsconfig 的 extends 链走到的每份配置（自身在前；断链列出断前走到的），索引键的输入；降级应答两者为空表。Node 的内建模块表仍是定义包的
> `ladder.ts`；定义包的 `resolve.configs` 加 `package.json` 与 `tsconfig.json`（hello 的 `tablesDigest` 随之变）。`inspect` 加 `jsonc` / `jsoncAccepts` / `tsconfig` /
> `tsReached` / `package`。golden：`resolve/golden` 加第 12 对（TS / TSX 十五个站点：R1–R5 每一级、ESM 改写、paths 的歧义、成员 exports 的模式与 `null`、内建与
> `node:` 名、站外，带一条 extends 链）、第 13 对（同一请求不带事实：只答 `tsWanted`）与第 14 对（同一事实带两次，按名拒绝），hello 的 `tablesDigest` 与
> `tables` 第 2 对的 `configs` 随之变，其余 golden 不动。
> **9.0.0 同版加性**（Rust 阶梯进核，W2-text 阶段 F，2026-10-06；设计册 §6 W2b 行与 §11 第 68–72 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 Rust（码 3，站点种类 `mod_decl` 与 `use`），Rust 站点带 1-based 行号（`[lang, kind, from, spec, line]`，同 Java）；请求加性 `rs.packages`
> （走查到的每个 `Cargo.toml`，严格升序：第四级的成员）、`rs.crateRoots`（`[graph] crate_roots` 声明的根，严格升序）、`rs.manifests`（声明目标那一遍要 crate 根的
> `Cargo.toml`，严格升序）与 `rs.owners` `[[文件, Cargo.toml]]`（按文件严格升序，文件须在走查里，否则按名拒绝 `rs.owner i: its file is not walked`）。`ts.facts` 加三种问法：
> op 3 = 路径 a 的 TOML 文档（答 0 不是文件、1 是文件但读不成 TOML、2 带测量侧解码出的文档：表为对象、字符串为字符串），op 4 = Rust 文件 a 在第 b 行（0-based，
> 十进制）的语法事实 `{depth, mods, items, ns, uses}`，op 5 = 它的顶层面 `{defs, uses}`（答 0 读不到或解析不成、2 带事实；形不对按名拒绝 `answer out of range`）；
> 测量侧首问带走查到的每个 `Cargo.toml` 的文档与每个 Rust 站点那一行的 op 4。应答加性 `crates`（`rs.manifests` 里每份读得出的 `Cargo.toml` 在走查里的 crate 根，
> 升序并集），`private` 并入 `rs.owners` 里被所属 Cargo 包留作私有的文件（包有名字且没有 lib 目标，或有 lib 目标而文件是它的 bin 根）；结果的结果码加 4 = 经再导出
> 一跳到定义文件（`[级, 4, 目标, -1]`，R5）。降级应答 `crates` 为空表。Rust 工具链自带的 crate 表仍是定义包的 `ladder.rs.builtin`；定义包的 `resolve.configs` 加
> `Cargo.toml`（hello 的 `tablesDigest` 随之变）。`inspect` 加 `cargo`。golden：`resolve/golden` 加第 15 对（Rust 二十个站点：R1 的 `#[path]` 与 E0761 歧义、
> R2 两个根的取舍与歧义、手折的 `use`、R3 的 `self` / `super` 与内联模块、R4 的成员 crate / 依赖 / 工具链 / 站外、R5 经 `pub use` 一跳，带 crate 根与包内私有）、
> 第 16 对（同一请求不带事实：只答 `tsWanted`）与第 17 对（`rs.owners` 的文件不在走查里，按名拒绝）；既有十对应答（第 1–5、7、8、10、12、13 对）各多一个空的
> `crates` 键，hello 的 `tablesDigest` 与 `tables` 第 2 对的 `configs` 随之变，其余 golden 不动。
> **9.0.0 同版加性**（七个请求上限进定义包，算法轨 W1 第 1 项，2026-10-06；设计册 §11 第 73–75 条；9.0.0 未发布，同上不另升版号）：
> 定义包 `limits` 加 `caps {scan_rows, flow_rows, merge_groups, merge_tree_nodes, structure_nodes, arch_files, arch_refs}`——scan / flow / merge / structure / arch
> 五族契约的请求上限（`CE.Scan.Cost.scanRowCap` 等），测量侧按它排请求、不再留镜像；各族的请求与应答不动。hello 的 `tablesDigest` 与 `tables` 第 2 对随之变，其余 golden 不动。
> **9.0.0 同版加性**（query 的扫描器、目标头与模式名进核，算法轨 W1 第 2 项，2026-10-06；设计册 §11 第 77–79 条；9.0.0 未发布，同上不另升版号）：
> `query/1` 请求加性 `texts` `[前奏, 规则文件 | null, 问句 | null]`——带它时核自己扫（`CE.Query.Lex`），`program` 与 `prelude` 取扫出的记号与前奏子句数
> （不带 `texts` 的请求照旧读 `program`）；扫不成的 `texts` 按名拒绝 `texts: <源> <行>:<列>: <原因>`。加性 `lex: true` 只要扫的结果、不判、不计价：应答
> `lexed`（扫不成只答 `{fault: [位置, 原因]}`，位置读作 `源 行:列`；扫成为 `fault: null` 与 `tokens`、`clauses`、`prelude`、每个记号的 `at`、`preds` 每个谓词的码与名、`sets` 与
> `setAt`、`names` 每个名字常量的哈希与拼写、`referenced` 程序读的事实表、`heads` 每个目标的头名与列），`inspect: true` 另附原始记号、变量表与目标；`lex`
> 不带 `texts` 按名拒绝 `lex without texts`。golden：`query/golden` 前八对的请求改带 `texts`（应答逐字节不动），加第 9 对（只扫前奏）；`*.rules` 钉 LF
> （`.gitattributes`：前奏以 `include_str!` 编进测量侧，它的字节就是请求行）。
> **9.0.0 同版加性**（报告渲染胶水进核，W7，2026-10-06；设计册 §6「W7 状态」与 §11 第 83–88 条；9.0.0 未发布，同上不另升版号）：
> `document.request` 加性可选 `strings`——类名 → 嵌套的 JSON 数组（每个引用整数一层；不带整数的类是一个字符串）；在场时核在装配之后解每个引用 `{"$": [类, 整数…]}`
> （缺省按整数逐层取；十条族规则：arch `slashed`、deadcode `node_name`、flow `unit` / `var`、merge `text` / `clipped`、erase `diff`、trend `short`、docdup `seg`），
> 填每行的 `{}` 洞，行答 `[流, 文本]`；解不出的引用或洞数与引用数不符 = 文档降级 `unresolved_reference: …`。`strings` 在场而请求没带时，核自己算 arch 的
> `rankFiles` / `rankDirs` / `widths`、flow / sites 的 `rankFiles` 与 join 的 `rankPaths`。不带 `strings` 的请求逐字节答旧形（guard、query 照旧在测量侧绑定）。
> 请求键 `inspect` `{refs, docs, lines}` 只给差分门用（应答加 `inspected` `{refs, docs, lines, rows}`），产品从不送。golden：`document/golden` 加第 121–123 对
> （churn 带 `strings` 的英文与中文两对、路径表短一截的一对：`unresolved_reference`），其余 golden 不动。
> **9.0.0 同版加性**（同角色顾问的词袋进核，W6 第 2 项，2026-10-06；设计册 §6 W6 行与 §11 第 89–93 条；9.0.0 未发布，同上不另升版号）：
> 新能力 `bags/1`，请求 `bags.request`：`units` `[[键, kind 词, ret, [被调用名原文…], [字面量种类…], [[结构 kind, 次数]…], [注释行…]]]`（ret = `null` 不是可调用单元、
> `0` / `1` 是否声明返回；结构 kind 严格升序、0 ≤ kind < 2^64、1 ≤ 次数 < 2^32，违者按单元下标点名拒绝）、`texts`（自由文本查询的原文）与 `inspect`（码点，
> 只给差分门用，产品从不送）。应答 `bags` / `texts` 每个单元 / 每段文本一张 `[[词项, 通道, tf]]`（词项升序，通道 0–5 = N P C D S L）、`chars`（每个码点的
> alnum / numeric / lower / upper 与完整小写映射）、`counts` `{units, texts, terms}`；标识符切分、停用词、Porter 词干、带通道标签的 fnv1a、形状拼写与
> 「先到的通道留下、tf 相加」的装袋次序全在核（`CE.Similar.{Bags,Terms,Stem,Chars,Lower}`），超过容量（单元、文本、码点与每个单元的每个列表元素合计 1,048,576）
> 降级 `bags_too_large`。测量侧在索引刷新时每个文件问一次、自由文本查询问一次；词不入库，库里仍只有哈希。golden：新文件 `bags/golden` 四对（满单元带文本、
> 匿名 / impl / 重复被调用名、`inspect` 与非 ASCII 文本、`ret` 越界按名拒绝）；hello 的 `capabilities` 加 `bags/1`（`tablesDigest` 不动），其余 golden 不动。
> **9.0.0 同版加性**（Markdown 阶梯进核，W2-text 阶段 G，2026-10-06；设计册 §6 W2b 行与 §11 第 94–98 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 Markdown（码 5，站点种类 `link` / `image` / `ref_link` / `ref_def` / `url`）；请求加性 `assets`（走查到而索引不解析的文件，严格升序：R1 的第二个
> 候选集）与 `md` `{slugs, refs}`——`slugs` `[[文件, [锚…]]]` 是每个走查到的 Markdown 文件的锚集（测量侧读出的渲染标题 slug 与原样的 HTML 锚 id，按文件严格升序，
> 文件须是走查里的 Markdown 文件，否则按名拒绝 `md.slugs i: not a walked Markdown file`），`refs` `[[文件, [[标签, 目标]…], [用到的标签…]]]` 是批里每个带引用站点的
> 文件的定义（原文、按文本顺序，代码与注释之外）与它的引用链接写出的标签（按文件严格升序；引用站点的文件缺表按名拒绝
> `site i: a Markdown reference site without its file's table`）。两者只在批里有 Markdown 站点时带，随首问发出，不加问答轮。标签的折叠（空白折成一个空格、Rust
> 的 `to_lowercase`，含 Final_Sigma）与「同标签第一条定义胜」在核。结果码加 5 = 段（`[级, 5, 文件, -1]`，段名在应答加性键 `sections` `[[行, 段名 | null]]`：R2 锚集
> 恰好命中一个时是解码后的片段，否则 `null`；R4 是写出的片段）与 6 = 惰性（没有引用链接用到的定义，目标照常解析、不计活性）；每份应答（含降级）都带 `sections`。
> `inspect` 加 `lower` / `fold` / `url`。golden：`resolve/golden` 加第 18 对（Markdown 十八个站点：R1 文件、目录与资产，R2 命中、重名与解码后的非 ASCII 锚，
> R4，R5 的协议与站点根，R3 的折叠、Final_Sigma、缺定义与惰性定义）与第 19 对（同一请求不带 `refs`，按名拒绝）；既有十二对应答（第 1–5、7、8、10、12、13、15、16 对）
> 各多一个空的 `sections` 键，hello 与 `tables` 不动。
> **9.0.0 同版加性**（目录树与建表进核，算法轨 W1 第 3 项，2026-10-06；设计册 §6「W1 状态」与 §11 第 99–103 条；9.0.0 未发布，同上不另升版号）：
> 三族请求加性带路径原文，核自己建目录树与按目录的表（`CE.Structure.{Tree,Raw}` / `CE.Arch.Tables` / `CE.Query.Tree`），建出的表解进原来的整数字段，之后的契约与判决不动。
> `structure.request` 加性 `paths`（走查到的判决语言路径）、`refPaths` + `refPairs` `[[a,b]]`（图的 measured 文件与文件到文件的弧，按 `refPaths` 下标）、`layout` `[[目录, 权重]]`、
> `staleDocs` `[[文档, 时间, [目标时间…]]]`（`--days`）、`clonePairs` `[[a,b]]` 与 `deadPaths`（`--deep`）；应答加 `tree` `[[dirId, parent, depth, subdirs, files]]` 与 `dirs`
> （每个目录的路径，根 `.`），降级时加 `priced`（核计价的行数），`inspect: true`（差分门用，产品从不送）另附 `built`（核建的按目录表）；路径放不进树或 layout 指不到目录时
> 不判、答 `fault`（原句）。`arch.request` 加性 `paths` / `lines` / `arcs` / `sections` / `packages` `[[slot, 目录]]` / `focusPaths`；应答加 `tables`
> `{files, dirs, edges, pkgEdges, focus}` 与 `dirNames`（根 `""`），`--impact` 指不到 measured 文件时答 `fault`。`query.request` 加性 `tree` `{paths, packages}`：核只建程序读的
> 目录表（2–5），应答加 `dirs` `[[标签, 名字, 名字哈希]]`。路径形与旧的整数表同送按名拒绝（`paths beside the dir-keyed table …` / `paths beside the table …` /
> `facts <码>: a directory table beside the tree`）；不带路径的请求逐字节答旧形。golden：`structure/golden` 加第 21–22 对（路径形带 `inspect`、layout 故障）、`arch/golden`
> 加第 8–9 对（路径形、`--impact` 故障）、`query/golden` 加第 10 对（`tree`），其余 golden 不动。
> **9.0.0 同版加性**（HTML 阶梯进核，W2-text 阶段 H，2026-10-07；设计册 §6 W2b 行与 §11 第 104–108 条；9.0.0 未发布，同上不另升版号）：
> `sites` 的语言加 HTML（码 10，站点种类 `href` / `src` / `srcset` / `action` / `link_asset`）；请求加性 `html` `{docs}`——`docs` `[[文件, lang, base, canonical, ogUrl, [[hreflang, href]…], [id…]]]`
> 是每个走查到的 HTML 文件、以及批里 HTML 站点所在而未被走查的文件，测量侧从语法树读出的 `<html lang>`、第一个 `<base href>`、第一个 canonical、第一个 `og:url`（各取第一个非空值、原样，缺则 `null`）、
> 按文档顺序的 hreflang alternate 与 `id` 集；按路径严格升序，文件须是请求里的 HTML 文件（`html.docs i: not an HTML file of the request`），HTML 站点的文件缺行按名拒绝
> （`site i: an HTML site without its file's document`）。`<base>` 与站点的字符引用解码、canonical / `og:url` / 本页语言的 alternate 推出的服务 URL、主机与部署根、R1–R5 与跨页片段对目标页 `id` 集
> （Markdown 目标对 `md.slugs`）的校验都在核；`assets` 与 `md.slugs` 在批里有 Markdown 或 HTML 站点时带，随首问发出，不加问答轮。段的结果码与 `sections` 同 Markdown（码 5，段名
> 是解码后的片段、恰好命中一个 `id` 时才有）。`inspect` 加 `htmlRefs`（字符引用解码与主机拆分）与 `htmlPage`（一页推出的 base、主机与根）。golden：`resolve/golden` 加第 20 对（HTML 十九个站点：
> R1–R4、段、本主机绝对 URL、他主机与协议、空值三种、字符引用）与第 21 对（同一请求 `html.docs` 为空，按名拒绝），其余 golden 不动。
> **9.0.0 同版加性**（W2-text 阶段 Z 收尾，2026-10-07；设计册 §11 第 109–112 条；9.0.0 未发布，同上不另升版号）：`tables/1` 的 `limits.caps` 加性两键——`bags_items`
> （`bags/1` 一个请求的项数上限，即 `CE.Similar.Bags.bagsCap` 1,048,576，按该族契约的数法：单元、文本、`inspect` 与每个单元的被调用名、字面量、结构与文档各算一项）与 `line_bytes`
> （协议一行的字节上限 `maxLineBytes` 33,554,432，自 `CE.Protocol` 移入 `CE.Protocol.Version`、原处照旧导出）；测量侧按这两条把一次刷新的全部词袋装进尽量少的 `bags/1` 请求，
> hello 里定义包的摘要随之变。`resolve/1` 的线形不变：核只改了哪一轮在 `tsWanted` 里点名哪些事实（一层能点名的同一轮问），测量侧首问另带每个 Rust 站点所在目录及其祖先的
> `Cargo.toml` 探问（到第一个是文件的为止，原由首轮应答点名）；每个结果只在全部事实到齐后写出，答案与事实在哪一轮到达无关。golden：`tables/golden` 的应答与
> `handshake/hello-ok` 的摘要机器重生成，其余不动，请求行数不变。
> **9.0.0 同版加性**（内置规则包，v2.33 规则包车道，2026-10-07；设计册 `docs/reference/analysis-track.md` §4.6 与 §13 第 54 条；9.0.0 未发布，同上不另升版号）：
> `query.request` 加性 `pack` `[[名, 参数…]…]`——`ce.toml` `[rules.pack]` 声明的项（`no_dir_cycles` / `fan_in_max` / `fan_out_max` / `layers` / `forbid`），未声明即无此键；
> 须与 `texts` 同送。核（`CE.Query.Pack`）把每项渲染成一段 CE Datalog，作为第四个源（记号 src 3，定位读 `pack 行:列`）夹在前奏与规则文件之间扫，前奏与包的子句合为不可重定义的出厂子句；
> 谓词前缀 `pack_` 保留，规则文件或问句定义任何 `pack_…` 谓词即程序错误 7。词法应答（`lex: true`）加性 `packText`（渲染文本，仅带包时出现）。渲染不了的按名拒绝（`pack: unknown item …` /
> `pack <名>: declared twice` / `pack layers: … a layering needs at least two` / `pack layers: … over the cap 16` / `pack forbid: … over the cap 64` / `pack without texts` 等）。
> 不带 `pack` 的请求逐字节答旧形。golden：`query/golden` 加第 11 对（五项全开的判决）与第 12 对（同一包的词法应答带 `packText`），其余 golden 不动。
> **9.0.0 同版收紧**（去碎片化核车道，v2.33 步 11a，2026-10-12；设计册 `docs/reference/analysis-track.md` §13 第 56 条；9.0.0 未发布，major 之内收紧不另升版号）：
> 测量侧一向都送、只有缺席臂在核里活着的五个键改为必送——`scan.request` 的 `naming` / `events` / `knobsFence`、`erase.request` 的 `targets`、`graph.request` 的 `unres`；
> 缺哪个就按名拒绝 `<键>: required at 9.0.0`（`CE.Wire.Rows.required`，一个键一句；scan 的次序是行 → 档 → naming → callEdges → events → 类 → fence，graph 在退役键之后、各表之前）。
> 随缺席臂一起走的旧形：scan 的应答 `failed` 每次都在（降级应答也在）、`derived` 每次判决都在；erase 的 `kept` 每次判决都在；graph 的死行恒为三列 `[i, verdict, confidence]`。
> `flow.result` 的发现行加第六列 `judged`（0 / 1，`CE.Flow.Document.judgedFinding`：种类非顾问且单元的语言过了精度门；文档的 `judged` 读同一个谓词），测量侧读这一位、不再自己合取。
> 定义包加性：`limits` 三组——`graph` = `{scc_floor, unmentioned_cap}`（`CE.Graph.Cost.sccFloor` / `unmentionedCap`）、`zone` = `{warn_permille, ask_permille}`（`CE.Verdict.Cost` 的两条档线）、`score_defaults` = 每个判决旋钮的默认值（键名即线上旋钮名，`CE.Verdict.Knobs.defaultsEcho`，降级 verdict 应答回显同一份）；`document.merge.reasons`（merge 理由按码）；`tombstone` 表加 `kind_names`（`CE.Tombstone.kindNames`，墓碑行种类按码）。hello 摘要随之变。
> 应答信封只有一处拼写（`CE.Wire.Result` 的 `envelope` / `replyLine` / `resultLine` / `faultLine`，族名一处 `CE.Wire.Families`），graph / verdict 的降级与判决同一个应答函数——这两条应答字节不变。
> golden：`scan/golden` 26 条请求行全改（缺的三键补齐；第 1 对把预判的 fn-naming 值改成命名事实，第 10–15 对把裸认知行改成 `[3,4,5]` 三元组与等量的带标签跳转事件、调用边改指认知行，第 26 对改钉 `events: required at 9.0.0`）、
> `erase/golden` 第 1–8 对补 `targets`、`graph/golden` 22 条补 `unres: []`、`flow/golden` 第 1–5 对应答多一列、`tables/golden` 与 `handshake/hello-ok` 的摘要，全部机器重生成，请求行数不变。
> 定义包里 Rust 原先自留字面量的六处改读包（`limits.zone` / `limits.graph` / `limits.score_defaults` / `document.merge.reasons` / `tombstone.kind_names`，值与被删的字面量逐个相等，各由一条腿钉住）。报告文档（同一车道；由请求里已有的事实推得的值归核陈述，网页删掉自己的算法）：`ce.erase-plan` 0.3.0 → 0.4.0 加性 `run`（`{applied}`：本次 apply 擦掉的行数，没跑 apply 为 null；请求本就带 `apply` / `applied` 两个事实）、`ce.erase-trail-report` 0.1.0 → 0.2.0 每条记录加性 `stamp`（`ts_ms` 的 UTC 时戳，`CE.Erase.Document.utcStamp`，`ce erase --log` 的控制台行读同一个字段）、`ce.structure-report` 0.6.0 → 0.7.0 `splitCandidates` / `sizeExempt` 每行加性 `roi`（控制台印的一位小数文本 `CE.Text.fixed 1`；成本为 0 的无缝行为 null）——这三份随 1.8.0 发出，各升一个 minor；`ce.query-report` / `ce.rules-report` 0.1.0 未发布，版本内加性：每个目标 `answers`（它的答案在 `answers` 里的下标）、每个答案 `proof`（它根以下的推导行在 `proof` 里的下标）、每个推导行 `depth`（到答案根的边数，沿父列只走向更小的结点号，故任何请求都会停）。旧键逐字不变。golden：`document/golden` 第 2、4、27、28、63、64（query / rules）、17、32、60（structure）、95–99（erase）、101–105（trail）对的应答，`tables/golden` 与 `handshake/hello-ok` 的摘要（目录里三份 schema、erase 空文档的 `run`），请求行不变。
> **9.0.0 同版补记**（线路车道，v2.33 步 11b，2026-10-13；设计册 `docs/reference/algorithm-track.md` §11 第 118 条；9.0.0 未发布，同上不另升版号）：
> `tables/1` 的 `limits.caps` 加性两键——`erase_rows`（`CE.Erase.Cost.eraseRowCap` 4,096：擦除判决是一个请求、不能分块，测量侧发出之前按名拒绝 `erase: N candidates over the core's erase_rows cap M; …`）与 `trend_rows`（`CE.Trend.Cost.trendRowCap` 4,096，行与声明的旋钮行合计：测量侧量任何一个提交之前按名拒绝 `trend: --commits N over the core's trend_rows cap M …`）；`doc_seq_cap` 早在 `limits.docdup` 里、测量侧此前不读，现在读：序列超过它的段与超 `doc_set_cap` 的段一起记进 `over_cap_segments`，它的对不判。hello 摘要随之变。
> 拒绝不是断链：核的拒绝（回显本请求 id 的 `error`，或无 id 的 `too_large`）不作废会话，daemon 的核链只在帧丢了时才计失败、退避（`Link::is_broken`），钩子的四类请求（fourclass、tombstone、flow、document）收到拒绝答具名降级、下一次钩子照常判。测量侧按行上限排每一族的请求：整语料一遍与会话路（`resolve/1`、`bags/1`）发出前量行；`moves/1` 按行数、单元数与字节三者装包；lockstep 两族（`clone/1`、`docdup/1`）的块超行就对半再分；一对单独超行的按名拒绝、不发。`erase/1` 与 `trend/2` 的降级应答读作核的具名原因（`erase/1 degraded the plan (…)` / `trend/2 degraded the judgment (…)`），不再读作镜像漂移。
> 收紧：`verdict` 的 `continuous` 行与基线的 `baseline.continuous` 行，值列与实体列同按 u64 校验，越界按名拒 `outside u64`（基线行此前两列都不校验）。
> golden：`scan/golden` 加第 27 对（缺 `naming`）与第 28 对（缺 `knobsFence`）、`erase/golden` 加第 15 对（缺 `targets`）、`graph/golden` 加第 27 对（缺 `unres`），各答 `<键>: required at 9.0.0`；`tables/golden` 与 `handshake/hello-ok` 的摘要机器重生成，其余不动。
> **9.0.0 同版改动**（C 族替代记号归一类，v2.33 步 11b，2026-10-13；语言扩展册 D19；9.0.0 未发布，同上不另升版号）：`tables/1` 的 `scan.<lang>.coc_operators` 一项是一个算子类、可写几种拼写（空格分开），测量侧送的算子 id 是类的下标；C / C++ 由 `['&&', '||', 'and', 'or']` 改为 `['&& and', '|| or']`，`&&` / `||` 的 id 不变（0 / 1），其余语言仍一项一种拼写。golden：`tables/golden` 第 1 对（两张 C 族表与包摘要）与 `handshake/hello-ok` 的 `tablesDigest`，机器重生成，请求行不变。
> **9.0.0 同版放宽**（协议一行的字节上限，v2.33 步 11b，2026-10-13；设计册 `docs/reference/algorithm-track.md` §11 第 120 条；9.0.0 未发布，放宽按 §2 是 minor，同版不另升版号）：
> `maxLineBytes` 33,554,432 → 134,217,728 B（128 MiB），`readBudget` 67,108,864 → 268,435,456；`limits.caps.line_bytes` 答新值；测量侧的分批与按行预检照旧读这一个数，规划不变。
> golden：`tables/golden` 的应答（`line_bytes`）与 `handshake/hello-ok` 的包摘要机器重生成，请求行数不变。
> **9.0.0 同版收紧与加性**（判决算术车道，v2.33 步 11b，2026-10-13；设计册 `docs/reference/algorithm-track.md` §11 第 121 条；9.0.0 未发布，同上不另升版号）：
> `verdict/1` 的容差表加第四个码 3 `tolAbsCoc`（默认 1，`CE.Verdict.Cost.tolAbsCoc`；ce.toml `[score] tol_abs_coc`），棘轮的全局绝对腿按行的 metric 取：文件行数行（0）+10 行、函数认知复杂度行（1）+1 点，比例腿两者同；旋钮回显与降级应答的回显多一个键 `tolAbsCoc`，定义包 `limits.score_defaults` 同加（tables 摘要随之变）。阈值表码 1 `rewriteNum` / 3 `cochangeFloor` / 4 `violCost` 小于 1 按名拒绝 `knob below 1`（码 0 仍可为 0，码 2 仍是 `zero denominator`）。连续行与基线行的 metric 码上界改为判决自己的 `metricTop = 1`（此前借 `scan/1` 等级表的 6，码 2–6 被收下、进棘轮、从不计价），拒绝句 `unknown metric code` 不变。软线 S 在对数空间取中位：偶数个样本取两中值的几何中值，以四次方精确整数开方计算（奇数个样本逐字节同旧），确立时上界取 `min softMax H`；`zonePenalty` 以 `min S H` 为开口线，过硬线的文件不再计 0。`structure/1` 加性：请求可带 `classKnobs`（与 `verdict/1` 同形同一份类表），`seamFiles` 行可带第三列文件类号（0 = 无类；类号小于 0 或过规则包的类上限按名拒绝 `class beyond the fence`，畸形行的拒绝句改为 `need [file,total(,class)]`；没有 `classKnobs` 的类号按全局曲线定价），带类的文件按其类的开口线与硬线给缝定价（`CE.Verdict.Soft.classedZone`，与评分尺寸轴同一个解析）；无类的请求两列、不带 `classKnobs`，字节不变。测量侧在 `file_lines_fail = 0`（无硬线）时不再送结构旋钮 13（核的 750 判）。golden：`verdict/golden` 十三条应答多 `knobs.tolAbsCoc`，`tables/golden` 与 `handshake/hello-ok` 的摘要，机器重生成，请求行不变。
> **8.2.0–8.5.0**（W3 四族，8.1.0 之上的四个加性 minor，计划 v2.33 算法轨 W3，2026-10-03；设计册 `docs/reference/algorithm-track.md` §11 第 29–38 条；
> 8.2.0 `candidates/1` + `clone/1` 的 `decide` + `tables/1` 的 `limits`、8.3.0 `rank/1`、8.4.0 `docpairs/1` + `docdup/1` 的 `seqs`、8.5.0 `moves/1`，四族同批落地，server 恒答 8.5.0）：
> ① `candidates.request` = 准入单元行 `[lang, file, key, nodes, start, end, kind, count…]`（文件 / 键 / kind 都是请求内的稠密码，文件码与键码按文本排序
> 秩，直方图之和须等于 `nodes`）、每单元的 shingle 集、指纹实例 `[hash, file, line, tok]`、近似段锚 `[fileA, lineA, fileB, lineB]` 与 `exhaustive`；
> 应答 = 保留对 `pairs=[[a, b, sources]]`（升序，位 0–4 = S1–S5）+ `raw=[[位, lang, 对数]]`（每源每语言去重后的对数）+ `bandGroups`（S4 桶大小分布）+ `counts`（`union` / `crossLanguage` / `unowned` / `selfPairs` / 两界剪掉的数 / 存活 / 两种热组 /
> S5 四数）；`clone.request` 加性可选 `decide=[[ted,n1,n2]]` → 应答 `decided` 逐行给本核的判定位（缓存回放的行）。
> ② `rank.request` = 语料标量、查询袋 `[term, channel, tf]`、`exclude` / `seen` / `k` / `widen`、词的 `[term, df]` 与 postings `[term, seat, tf]`、
> 座位长度、PPMI 的 `words=[[term,marg]]` 与 `pairs=[[a,b,nab,margB]]`；应答 = `hits=[[seat, score, scoreNum, N, P, C, D, S, L]]` 与 `scoreDen`、
> `added=[[term,channel]]`、加权袋 `query=[[term,weight]]`、计数。③ `docpairs.request` = 段的严格升序 shingle 集；应答 = 候选对 `[a,b]` 与粗筛账
> （`lshPairs` / `seedPairs` / `hotBands` / `hotShingles`）；`docdup.request` 加性 `seqs`（未排序 shingle 序列）+ `[i,j]` 对 → 核取集合、量逐字段，
> 应答行多带 run，与 `sets` 同送按名拒。④ `moves.request` = `keys`（键码 → fnv1a64）+ 每对两侧的 `lines=[[内容码, fnv1a(trim), 宽]]`、`changed`、
> `units=[[键码, kind, 起, 止, 可堆叠]]`；应答每对 `counts` / `moved` / `relocated` / `declRem` / `declAdd` / `dupSpans` / `runsRem` / `runsAdd`；
> 行 > 4,194,304 或单元 > 262,144 → 具名降级 `moves_too_large`。定义包加顶层键 `limits`（`CE.Limits`），`tablesDigest` 随之变。各族旧核无此
> 能力 = 测量侧具名降级；既有族字节零变化（既有 golden 只动 proto 字面、hello 能力表与 tables 摘要；新增 candidates / rank / docpairs / moves 四份 golden，
> clone 与 docdup 各加两对）。daemon 协议（2.3.0）不动。
> **8.1.0**（引用阶梯的查找进核，8.0.0 之上的加性 minor，计划 v2.33 算法轨 W2a，2026-10-03；设计册 `docs/reference/algorithm-track.md` §6 W2 行）：
> 新族 `resolve/1`（`resolve.request` → `resolve.result`）：Python / Lua / Go / C·C++ 四个语言的引用阶梯的「查找」改在核里做——试哪些候选位置、
> 按什么级序、什么算命中、歧义与拒答、External / OutOfScope 分类、按文件集建的逐语言索引（C 的编译数据库座位与强制包含弧在内）。过线只有整数：
> 请求 `segs`（段 id 个数）、`vocab`（与定义包 `resolve.words ++ resolve.affixes` 逐项对齐的段 id）、`affixes` `[[affix, prefix, whole]]`、
> `dirs` `[[parent, seg]]`、`files` `[[dir, base, lang, walked]]`、`sites` `[[lang, kind, from, form, token…]]` 与逐语言配置事实（py `roots` / `deps`、
> lua `roots` / `templates`、go `mods` / `replaces`、c `roots` / `chains` / `seats` / `jsonDirs` / `flags` / `includes`）；仓库里的名字、路径与说明符文本
> 不过线（§5.9.2），段文本留在测量侧的驻留表。应答 `results` 每站点一行 `[rung, outcome, target, reason]`（outcome 0 文件 / 1 包目录 / 2 External /
> 3 未解析，缺位记 -1）、`forced` `[[unit, header]]`、`counts {sites, files, resolved}`；超 cap 答完整的降级应答 `resolve_too_large`（空表）。
> 定义包加顶层键 `resolve {words, affixes}`，`tablesDigest` 随之挪动。既有各族字节零变化（既有 golden 只动 proto 字面与 hello 能力表 /
> `tablesDigest`）；新增 `contracts/fixtures/resolve/golden.ndjson` 六对；电池 `ResolveProps`（十二腿）+ `ReferenceResolve`（按路径字符串另写一遍的参考，
> 200 例 1,620 站点逐站点同答，另一腿要求这些例子走到四个阶梯的每一级与每种拒答）。读者：图刷新的边扫描每次一个请求、只带需要解析的站点；
> 核答不了（无核 / 无此能力 / 降级）时这四个语言的站点存为未解析、文件记入 `resolve_pending`、meta `resolve_degraded` 记文件数，读边的面
> （`ce graph` / `deadcode` / `structure` / `check` / `join` 等）按名拒 `resolve_unavailable`，下一次有核的刷新结清两者；其余语言照旧在测量侧解析。
> **8.0.0**（退役失去读者的两个请求键 `judgedMask` 与 `patterns`，major，计划 v2.32 步 6，2026-10-03；设计册 `docs/reference/authority-track.md` §3 退役行与 §13 第 18、69、70 条）：
> `scan/1`、`graph/1` 与 `verdict` 的请求不再带 `judgedMask`——判决语言集由核自己的语言表给出（`CE.Lang` 每行的 `judged` 列，
> `CE.Wire.Mask.judgedMask` 一处折出）；仍带这个键的请求按名拒 `contract: judgedMask: retired at 8.0.0 — the core reads its language table`，
> 三族应答里的 `judgedMask` 回显（scan / graph 顶层、verdict 的 `knobs`）一并删除。`structure/1` 的请求不再接受 `patterns`（7.2.0 之前由产品
> 预分类的名字图案码表；ce 自 7.2.0 只发 `patternShapes`、由核 `CE.Structure.Shape` 分类）：带它的请求按名拒
> `contract: patterns: retired at 8.0.0 — the core classifies patternShapes`，单独送或与 `patternShapes` 同送都一样，此前的同送拒绝句
> `patternShapes: rides beside patterns (one road)` 退役；两个键的拒绝由 `CE.Wire.Retired` 一处拼出。请求键被拒是破坏性变更，按 §2 升 major：7.x 的 ce
> 对 8.0.0 的核、8.0.0 的 ce 对 7.x 的核，都在握手处按 major 不符拒绝。请求锚（§3）随之重锚到 8.0.0：全部 golden 的 request 行由
> `fixture_contract::regen` 机器重写（proto 低于锚的行改到锚，族 golden 的请求去掉退役键，`handshake/wire-errors` 的请求照原样问），
> `handshake/wire-errors` 新加一对钉住退役键的拒绝。应答逐对核过，除 proto 与回显之外字节相同，例外六对：graph 第 26 对与 scan 第 17 对
> （语言码 20 / 15 此前因请求掩码不含而按遗留路拒，现在语言表判它们在判决集内，照常判）、scan 第 18 对（此前钉 `judgedMask: negative`，
> 键退役后是一次普通判决）、wire-errors 第 2 / 3 对（错误信息里点名的 server 版本）与新加的 wire-errors 第 5 对。structure golden 里只带 `patterns`
> 的七对（1 / 3 / 6–10）由 regen 把这张表改拼成同一分布的 `patternShapes`（码 0–6 依次取位 5 / 6 / 12 / 44 / 9 / 20 / 64），判决键逐字节同、
> 应答多回显 `patternShapes=3`；两路同送的第 19 对照原样问，钉住新的拒绝句。`tablesDigest` 与 daemon
> 协议（2.3.0）不动。
> **7.10.0**（控制台文本，加性 minor，计划 v2.32 步 5，2026-10-01；设计册 `docs/reference/authority-track.md` §6）：
> `document.request` 可带 `lang`（0 en / 1 zh，缺省 0；其余按名拒 `document: lang is not 0 or 1`）；`document.result` 多两个键：
> `lines` = 该族在该语言下的控制台每一行 `[stream, text, ref…]`（stream 0 stdout / 1 stderr；数字与产品词已写进 text，每个引用在 text 里
> 留一个 `{}`、按序跟在后面，引用即文档里的类别化引用）与 `exit: {fail}`（该面的否决位；退出码 2 仍是测量侧自己的拒绝）；超 cap 时
> 两键按空请求答。`family` 多两个句子族 `guard`（PreToolUse 的拒绝理由，`say` 行一条规则一行）与 `audit`（Stop / precommit / commitmsg），
> `document` 为 `{}`、不进 `tables/1` 目录，`tablesDigest` 不变。arch / flow / merge / check / deadcode / graphscreen 的请求多几个只进 `lines` 的
> 测量侧事实（`widths` 表，`check` / `deny` / `only` / `roast` / `files` 事实，均可缺省、缺省读 0 / 空）与引用类 `clipped`，文档逐字节不变。既有判决族字节零变化
> （既有 golden 只动 proto 字面）；`contracts/fixtures/document/golden.ndjson` 加四十三对（每族一条 `lang` 1、守卫与审计每句两语、
> ROI 一位小数电池等）；电池 `DocumentProps5`。同一 minor 内（步 5A，未发布）`family` 再多十个带目录的报告族：`scan` / `dedup` /
> `clone` / `clone-units` / `docdup` / `erase` / `erase-trail` / `churn` / `trend` / `similar`，各带文档、`lines` 与 `exit`（scan 有 fail 条件、
> dedup / docdup / erase 在 `--check` 下越线、erase 轨迹有不可读行、trend 判 fail 或有失败点时为真，其余恒 false）；`tables/1` 的
> `document` 目录多十项（scan 另列规则名与 fail 条件名、dedup 的 `kgram` / `window`、erase 的类名 / reason 名 / kind / diff 上下文
> 行数、erase-trail 的日志路径与记录 schema、churn 的两个上限；每族另多 `pretty`——面按多行缩进印文档与否，scan / dedup 为
> true），`tablesDigest` 随之挪动；只进 `lines` 的请求事实与引用类见设计册
> §13 第 39 条。document golden 再加五十二对（每族非空 en / zh、有否决的族再一对否决例、空或降级请求、一条本族拒绝），原先问 `scan`
> 的未知族拒绝改问 `nosuch`；电池 `DocumentProps6` + `DocumentGen6`。读者（步 5 R0，wire 不动）：Rust 每个文档请求都带 `lang` 并绑定
> `lines`，`churn`、`scan`、`dedup`、`clone`、`clone-units`、`docdup`、`erase`、`erase-trail`、`trend`、`similar` 改印核的 `lines`、
> 退出码读 `exit.fail`、`--format json` 按目录的 `pretty` 印（scan / dedup 的 `--format sarif` 是绑定后文档的投影）——7.10.0 之前的核答不出
> `lines` 或 `pretty`，按名拒。
> 同一 minor 的读者（步 5 Rust 半第一部分，核与 golden 零改动）：PreToolUse 守卫把 `guard` 请求经 daemon **2.3.0** 加性的 `document{body}` 送到 daemon 持有的核链、按 `document_report{reply}` 取回并印出它的一句（[DAEMON.md](DAEMON.md) §1）；
> Stop / precommit / commitmsg 在审计自己的核链上问 `audit`，印它的行、按 `exit.fail` 拦；两处都绑不出时按本地规则判、说一句英文兜底。
> 同一 minor 的读者（步 5 Rust 半第二部分）：arch / flow / merge / query / rules / check / structure / join / deadcode / mentions / sites
> 十一个面改印核的 `lines`、退出码读 `exit.fail`，请求带上只进 `lines` 的事实；`tables/1` 目录 `document.flow.kinds` 每行在
> `[name, advisory]` 之后多中英两个显示标签（GUI 读它），`tablesDigest` 随之挪动，tables golden 与 hello-ok 重答。
> **7.9.0**（文档族第二批，加性 minor，计划 v2.32 步 4，2026-10-01；设计册 `docs/reference/authority-track.md` §5）：
> `document/1` 的 `family` 多七个：`check` / `structure` / `join` / `deadcode` / `mentions` / `sites` / `graphscreen`（图屏一次装出画布与内嵌的
> deadcode 文档）；每族的 `ranges` / `rows` / `facts` 键、行宽与每列的宇宙仍按族陈述，契约照旧按名拒，另加各族自己的检查（一行至多的可空表、
> 码表范围、按槽一行、`structure` / `mentions` / `sites` 不收 `degraded` 下标——它们今天没有降级文档）。判决应答自己的降级原因
> （`graph_too_large` / `verdict_too_large`）由核按码直接写进文档的 `degraded`。`tables/1` 的 `document` 目录多七项，包另多 `store` 表
> （`site_kinds`：站点 kind 名按存储码，转录自 `cli/src/graph/store.rs` 的 `KINDS`；4B 起测量侧读这一表、`KINDS` 删除），`tablesDigest` 随之变。
> 目录项另带测量侧送码要用的名字表（4B）：`check` 带 `failed`（fail 条件名，`CE.Verdict.Faces.failConditions` 的次序再加 `degraded`）与 `reasons`，
> `join` / `deadcode` / `graphscreen` 带 `reasons`（`graph_too_large` / `verdict_too_large`）——判决应答给的是名字，测量侧按名字在包里的位置送码，
> 包里没有的名字按名拒，不留副本。七族三面都问 `document/1` 并绑定（4B），判决没发生、文档答不出同 7.8.0。既有判决族字节零变化（既有 golden 只动 proto 字面与 hello / 包的 digest）；
> `contracts/fixtures/document/golden.ndjson` 多十对（七族各一正例 + 三条拒绝）；电池 `DocumentProps4`。
> **7.8.0**（文档族，加性 minor，计划 v2.32 步 3，2026-10-01；设计册 `docs/reference/authority-track.md` §5）：第十八族 `document/1`——不是判决族：不判任何东西，按判决已答的整数把报告文档装出来。
> 请求 `document.request`：`family`（`arch` / `query` / `rules` / `flow` / `merge` 五选一）+ `ranges`（每个可被引用的宇宙的大小，按族定键，含 `why`）+ `rows`（判决已答的行原样回送 + 文档要而判决不要的整数：秩、行号、成员号……，按族定表名、行宽与每列所指的宇宙）+ `facts`（标量计数，按族定键）+ `degraded`（null 或 `why` 的下标）；三对象各须恰好是本族陈述的键。
> 缺键、多键、行宽不对、下标出宇宙、`degraded` 越界、`degraded` 旁带判决的行或事实，都按名拒（code `contract`，`<表> <i>: <原因>` / `document: unknown family <名>` / `degraded: with rows <表>`），再加各族自己的检查（按槽一行的表、码表范围；flow 的 `shown` 行 −1 = `--kind` 给了目录里没有的名字，拒为 `shown <i>: unknown kind; the catalogue lists …`）。
> 应答 `document.result`：`document` = 与该族报告 JSON 同形的文档，被度量仓库的字符串位一律是引用 `{"$": [类别, 整数…]}`（类别按族陈述，如 `path` / `dir` / `unit` / `why`）、产品常量（schema id、kind 名、原因名）直接出字符串；`counts{rows}`；`degraded:false`。行总数 > `docRowCap` 1,048,576 → `degraded:true, reason:"document_too_large"`、`document` 为该族的空文档。
> 定义包（`tables/1`）加顶层键 `document`：每族 `{schema, empty}`（`flow` 另带 `kinds`〔每行 `[名, advisory]`〕与 `judged`），`tablesDigest` 随之变。五族三面都问 `document/1` 并绑定；判决没发生照样问（带 `degraded`），文档答不出 = 具名拒绝、退 2（设计册 §13 第 20 条）。既有十六判决族字节零变化（既有 golden 只动 proto 字面与 hello 能力表 / `tablesDigest`）；新增 `contracts/fixtures/document/golden.ndjson`；电池 `DocumentProps`。
> **7.7.0**（定义包族，加性 minor，计划 v2.32 步 1，2026-10-01；设计册 `docs/reference/authority-track.md` §4）：
> 第十七族 `tables/1`——不是判决族：不读仓库事实、不判任何东西，答的是核判决所用的全部语言与产品定义。请求 `tables.request`
> 只有信封三键（`type` / `id` / `proto`），多出任何键按名拒（code `contract`，「tables: unexpected key <k>」，只点名第一个）；
> 应答 `tables.result`：信封 + `digest`（包的规范字节——aeson 有序键、无空白——的 fnv1a64，JSON 整数）+ 十六个顶层键：
> `languages`（`rows` 每码一行 `{code,name,exts,scan_only,prose_only,judged,document,flow_judged}`、码 0..21；`machine_txt`；
> `mention_whole_run_exts`）、按语言报告名分的 `scan` / `flow` / `slot` / `sites`（无表的语言 `flow` / `slot` 为 `null`）、
> `calls`（`calls` / `protected` 按语言分 + `r_formals`）、`fourclass`、`ladder`（`hs.boot` / `java.packages`·`lang` /
> `ts.builtins`·`prefix_only` / `go.std` / `py.stdlib` / `lua.stdlib` / `rs.builtin`）、`walk`（`secret_globs` / `builtin_excludes`）、
> `outputs`、`docdup`、`keys`、`flags`、`tombstone`、`compdb`、`protocol`；表下的键 = 测量侧字段名或常量名的 snake_case，
> 共用片（TS / TSX、C / C++）只出拼好的每语言最终表。编码：元组为数组、`Option` 为 `null`、`NameStyle` 为 `"snake"` /
> `"mixed_caps"` / `"any"`；`Specifier` 为相邻标签对象 `{"form": <snake_case 变体名>, "arg": <载荷>}`，无载荷的变体无 `arg`
> （`first_named` 的载荷 `{"star": bool}`、`spanned` 的载荷 `{"from","to"}`）；空白分隔的名表出为字符串数组，行表出为
> `[头, [词…]]`。hello 应答加性 `tablesDigest`（同一个数），能力表加 `tables/1`。整数过线（§5.9.2，保护的是仓库数据）不受影响：
> 包里每个值都是产品常量，从核流向测量侧。既有十六族字节零变化（既有 golden 只动 proto 字面与 hello 能力表 / `tablesDigest`）；
> 新增 `contracts/fixtures/tables/golden.ndjson` 两对（全包 / 多一个键被拒）；电池 `LangProps`（码 0..21、扩展名唯一、判决掩码
> 0x17847F、flow 判决掩码 1540127 且蕴含判决、nest-only 种类不是单元种类、slot 种类集两两不交、flow 名表、C / C++ 只在 noreturn 上分、`digest` 是数据的纯函数、
> 族答全包且与 hello 同数）。步 1 时测量侧还不读包（子仓 `it/tables_equivalence.rs` 证核的转录与 Rust 原文逐键相等，步 2 随原文一起退役）。
> **步 2：测量侧改读**（同一未发布 minor，2026-10-01；设计册 §4.5）：既有十六族的请求、应答与 golden 一个字节不动；`tables.result` 的语言行加性一列 `flow_judged`——flow 家族的判决语言集（盲评精度考题过门的十门：python、typescript、tsx、rust、go、c、cpp、java、lua、r，掩码 1540127，蕴含 `judged`），原是 `cli/src/flow/mod.rs` 的 `JUDGED`，tables golden 与 hello-ok 的 `tablesDigest` 随之重答。`ce` 的每张定义表
> 改从 `tables.result` 读（`cli/src/tables/`），Rust 侧的表文本删除；包按「进程内存 → 缓存文件 `<根>/.ce/tables-<ce 版本>-<proto>.json`
> → 核」三级取，缓存以答包那份核二进制的 `{path, len, mtime_ns}` 加 `ce` / `proto` 为身份、以 Rust 自己对包字节算的 fnv1a64 验完整，
> 任一不符即重取、永不因旧缓存拒绝。三条具名拒绝（退 2）：无核（「core unavailable: … to answer tables/1」）、核无 `tables/1` 能力
> （「pre-7.7.0 core …: no tables/1」）、包缺键（「tables/1 from core <版本> (…) lacks a table: missing field `<键>`」）；此后每条核链的
> hello 若点名的 `tablesDigest` 不等于本次读到的包的 `digest`，按名拒（「core … names tables digest <n>, but this run read <m> from <缓存>」）。
> 请求里的 `judgedMask` 照发，值改由包的语言行算出。
> **7.6.0**（架构分析族，加性 minor，计划 v2.31 步 8 / 9，2026-09-30；ADR-008 细则第七期，设计册
> `docs/reference/analysis-track.md` §7）：第十六判决族 `arch/1`——请求 `arch.request`：`files=[[F,D,lines]]`
> （F = 行号自 0 连续，D = 所在目录，`lines` ≥ 0）+ `dirs=[[D,parent]]`（D = 行号；第 0 行是根、父 −1，其余父是更早的行，
> 父关系按构造是树）+ `edges=[[F,G,w]]`（文件 → 文件引用，按 (F,G) 严格升序、F ≠ G、w ≥ 1）+ `pkgEdges=[[F,D,w]]`
> （文件 → 目录的包粒度引用，按 (F,D) 严格升序、w ≥ 1）+ `focus=[F]`（`--impact` 点名的文件，严格升序）；五表缺席读作空；
> 应答 `arch.result`：`layers=[[D,level]]`（每目录一行：去掉 cuts 后无出弧为 0、否则 1 + 出弧目标的最大层）+
> `cuts=[[D,E,w,exact]]`（目录图的反馈弧集，按目录对出：强连通分量 ≤ 14 顶点按顶点子集 DP 求最小、`exact` 1；
> 更大按 Eades–Lin–Smyth 贪心并逐条试放回、`exact` 0 = 极小而未证最小）+ `clusters=[[F,c]]`（文件图上的确定性 Louvain，
> 簇号按簇内最小文件号重编）+ `misplaced=[[F,M]]`（簇的多数目录 M 在簇内的文件数严格多于 F 自己的目录）+
> `impact=[[F,depth]]`（自 `focus` 沿反向文件边 BFS，`pkgEdges` 读作引用该目录直属的每个文件，focus 自身 depth 0）+
> `metrics=[[D,fanIn,fanOut,instability]]`（互异目录数，去 cuts 前；instability = ⌊1000 · out ÷ (in + out)⌋，in + out = 0 记 −1）
> + `counts{files,dirs,edges,pkgEdges,focus,cuts,clusters,misplaced,impact}`；文件数 > `fileCap` 131,072 或
> `edges` + `pkgEdges` 合计 > `refCap` 524,288 → 完整降级应答 `degraded:true, reason:"arch_too_large"`（六表空、五张请求表仍计数）。
> 顾问族：无旋钮、无 fail 档、无条件位。契约拒绝 22 条按名（`ArchRefusals` 逐条钉：文件行形 → 目录行形 → 文件的目录范围 →
> `edges` → `pkgEdges` → `focus`）；电池 `ArchCases` / `ArchFasProps` / `ArchProps`（精确 FAS 对弧子集穷举与全排列两个参考逐权逐弧等价、
> 贪心 cut 无环且极小、对最小值的比只记录不断言、分层对 cuts、Louvain 不劣于全单点划分、影响面对不动点闭包、错位读法、两道上限、空请求、
> 计数九键）。既有十五族字节零变化（既有 golden 只动 proto 字面与 hello 能力表）；新增 `contracts/fixtures/arch/golden.ndjson`
> 七对（两目录环精确拆一条 / 包引用折到目录 / 五目录稠密环 / focus 影响面与错位 / 空目录 / 第二个根拒绝 / 十五目录成环的贪心 `exact` 0）。
> 旧核无此能力 = 测量侧具名降级：`ce arch` 的文档带 `degraded`「core offers no arch/1」，`judged::ask` 点名「pre-7.6.0」。
> **7.5.0**（克隆合并建议族，加性 minor，计划 v2.31 步 6 / 7，2026-09-30；ADR-008 细则第七期，设计册
> `docs/reference/analysis-track.md` §6）：第十五判决族 `merge/1`——请求 `merge.request`：`groups=[[g,family,helper]]`
> （按 g 严格升序；family 0 = T1/T2 组〔≥ 2 个成员，成员树须同构〕/ 1 = T3 对〔恰 2 个成员，按树编辑映射对齐〕；`helper` = 片段组合并后
> 辅助函数的头尾行数〔Python / Haskell 1、其余 2〕、整单元组 0，计入骨架行数）+
> `members=[[g,m,unit,lines,fileIndeg]]`（按 (g,m) 严格升序、m 每组自 0 连续；`unit` = 请求内成员号〔核只回显〕、`lines` =
> 整单元的行数或片段保留段的行数、`fileIndeg` = 成员文件在引用图上的入边数）+ `trees=[{lab,lld,leaf,slot,own,text}]`（按成员序每成员一棵；
> `lab` / `lld` = clone/1 的后序编码并共用它的形状契约，`leaf` = 叶结点源文本的 fnv1a64〔内部结点 0〕，`slot` = 位置类
> 0 语句 / 1 表达式 / 2 类型 / 3 声明名或局部赋值的裸目标 / 4 其他，`own` = 结点自己的匿名记号〔运算符 / 关键字 / 标点〕以 0x00 相隔的
> fnv1a64〔没有 = 0〕，`text` = 子树整条记号流的 fnv1a64；名字、路径、源文本都不过线）；应答 `merge.result`：
> `suggestions=[[g,params,kept,savings,feasible,reason]]`（每组一行按请求序；`kept` = 文件入度最大的成员、并列取最小 m；
> `savings` = 成员行数之和 −（骨架行数 + 成员数 × `callLines` 1）；reason 取洞序里第一个不可行洞：0 可行 / 1 洞在语句或其他位置 /
> 2 洞在类型位置 / 3 缺口洞的森林含语句〔先于 1、2〕/ 4 洞全可行但参数多于 `paramCap` 6 / 5 `no_savings`〔洞与参数都过、省不下一行〕；
> 自己的记号不同的结点是洞〔类其他〕，类其他的叶洞在两侧都是表达式的父结点下拓宽为父结点整棵子树〔类表达式〕，T3 对里一侧为空的间隙在两侧都是表达式的保留父对下同样拓宽，其余间隙类其他，
> 洞序 = 成员 0 的后序，参数按各成员的文本向量去重，各成员文本全同的洞不成参数也不出洞行）
> + `holes=[[g,hole,param,m,post,postEnd]]`（每洞每成员一行，`post` .. `postEnd` = 该成员此洞的首末根，叶洞同一结点两次、空侧 −1 −1）
> + `counts{groups,members,nodes,suggestions,holes,feasible}`；组数 > `groupCap` 4,096 或树结点合计 > `treeNodeCap` 131,072〔两道上限
> 下最宽的请求仍在协议的 32 MiB 行内〕→
> 完整降级应答 `degraded:true, reason:"merge_too_large"`（空表）。同批 clone/1 加性：树可带 `leaf` 列（`CE.Clone.WireTree` 的可选字段，
> `ted` 永不读；长度不符按名拒 `leaf length mismatch`），测量侧的 clone/1 请求仍只发 `lab` / `lld`，判决字节不动。顾问族：无旋钮、
> 无 fail 档、无条件位。契约拒绝 29 条按名（`MergeRefusals` 逐条钉：组行 / 成员行形状、成员对组、组的成员数、树数、每棵树的
> clone/1 形状契约与四列〔缺列 / 长度不等 / 位置类越界 / `own`、`text` 为负〕、T1/T2 组不同构）；电池 `MergeCases` / `MergeRulings`
> 〔合并家族第二代九条裁定各一例与反向探针〕/ `MergeProps`（反合一两律〔每个成员由骨架填入自己的值还原、没有参数可删〕与文本律〔两个
> 非空洞同一参数当且仅当文本向量相同〕
> 200 个生成的 T1/T2 组、`tedMapping` 与 `ted` 同距离且是合法 Tai 映射、洞的首末根、理由一致性〔可行恰为 0、0 必有省行、5 必无省行〕、
> 等缺口折叠、两道上限与两道上限下最宽的请求在行内、空请求）。既有十四族字节零变化（既有 golden 只动 proto 字面与 hello 能力表）；新增
> `contracts/fixtures/merge/golden.ndjson` 七对（无洞可行 / 三成员叶洞一个参数 / T3 缺口洞 / 语句位置洞 reason 1 / 七个参数 reason 4 /
> 不同构拒绝 / T3 一侧为空的间隙在表达式父对下拓宽为一个可行参数〔R3b〕）。旧核无此能力 = 测量侧具名降级：`ce merge` 的文档带 `degraded`「core offers no merge/1」，`judged::ask` 点名「pre-7.5.0」。
> **7.4.0**（函数内死代码族，加性 minor，计划 v2.31 步 3，2026-09-29；ADR-008 细则第七期，设计册
> `docs/reference/analysis-track.md` §5）：第十四判决族 `flow/1`——请求 `flow.request`：`units=[[u,lang,params]]`
> （按 u 严格升序；`params` = 该单元 var 表里形参的个数，不符按名拒 `params disagree with the var table`）+
> `stmts=[[u,seq,parent,kind,flags,aux]]`（每单元前序编号：同单元 seq 自 0 连续、父在前〔−1 = 单元体〕、单元按序出现；
> kind 0 block / 1 stmt / 2 if / 3 loop / 4 switch / 5 case / 6 try / 7 catch / 8 finally / 9 return / 10 throw / 11 break /
> 12 continue / 13 goto / 14 label / 15 noreturn-call；flags 五位 0 has_else〔if 的第二个子结点是 else、switch 有 default〕/
> 1 infinite / 2 fallthrough / 3 dynamic / 4 empty；aux 只在 break / continue / goto 上 = 目标 seq〔break 要包围它的 loop 或
> switch、continue 要包围它的 loop、goto 要本单元的 label〕、其余为 0；树形按名拒：if 的子结点数 = 1 + has_else、switch 的子结点
> 全是 case、case 只在 switch 下、catch / finally 只在 try 下且顺序 = 体 · catch* · finally?、stmt 与出口与跳转无子结点）+
> `vars=[[u,v,declSeq,flags]]`（v 每单元自 0 连续；declSeq −1 ⇔ 形参〔flags 位 0〕，否则本单元某语句；位 1 captured / 2 ignored /
> 3 address_taken）+ `uses=[[u,seq,v,mode]]`（按 (u,seq) 不降、同语句内按求值序可重复；mode 0 read / 1 write / 2 readwrite）；
> 应答 `flow.result`：`findings=[[u,kind,seq,v,seqEnd]]`（0 unreachable 极大连续段〔v −1〕/ 1 dead_store / 2 unused_local
> 〔seq = declSeq〕/ 3 unused_param〔seq −1，顾问〕；整表按元组升序）、`counts{units,stmts,vars,uses,findings,dynamicUnits}`；
> 四表合计 > 524,288 行 → 完整降级应答 `degraded:true, reason:"flow_too_large"`（空表）。判决 = 结构化控制流建图
> （`CE.Flow.Cfg`：try 体内每条语句都可能跳到本 try 的每个 catch、离开 try 的每条边先经 finally〔finally 的汇合点接所有待续目标的
> 并集——只加路径不减〕、return / throw / noreturn 经 finally 到出口、break / continue / goto 经 finally 到目标）→ 可达性
> （`CE.Flow.Reach`）→ 反向活性（`CE.Flow.Live`：同语句内按求值序倒走，同一语句对同一变量的多次写各自判、任一为死即报该行，写后无路径读到即死存储；captured / address_taken
> 不判死存储，ignored / captured / address_taken 不判未用；无任何读的变量只报未用不报死存储；不可达语句的写不重复报）；任一语句
> 带 dynamic 位的单元整体不判并计 `dynamicUnits`。无旋钮、无 fail 档、无条件位（`ce flow --check` 与守卫腿按 `[flow] tier`
> 读发现，步 5）。既有十三族字节零变化（既有 golden 只动 proto 字面与 hello 能力表）；新增 `contracts/fixtures/flow/golden.ndjson`
> 六对（不可达段 / 死存储 / 未用局部量 / 未用形参 / 经 finally 的 return〔不可达 + 死存储〕/ 树形拒绝一例；降级面由电池以
> 524,289 行的运行时请求探——夹具不装 7 MB）；契约拒绝 42 条按名（`FlowRefusals` 逐条钉）；随机结构化程序 200 例与不依赖控制流图的
> 轨迹参考（`ReferenceFlow`：树遍历枚举每条执行轨迹、每个循环头至多两次、try 体内每条语句都可交给 catch）逐条同。旧核无此能力 =
> 测量侧具名降级「core offers no flow/1 (pre-7.4.0)」（步 4 提交 A 已接线 2026-09-30：`cli/src/flow/wire.rs` 四表请求与严格 consume、`wire_batch.rs` 按 `rowCap` 分批与拒绝驱动的剔除；golden 六对的请求行改由真源码降出，应答只动 seq / v / 计数）。
> **7.3.0**（代码查询与架构规则族，加性 minor，计划 v2.31 步 1，2026-09-29；ADR-008 细则第七期，设计册
> `docs/reference/analysis-track.md` §4）：第十三判决族 `query/1`——请求 `query.request`：`program=[[kind,value]…]`
> 记号流（0 谓词码：事实谓词 0..26 / 程序谓词 ≥ 1000 按首现编号；1 变量按子句编号；2 整数；3 集合号；4 名字哈希
> 〔枚举常量同走这一路〕；6 匿名；10..33 标点与关键字——5 空着不用，其余 kind 按记号点名拒 `unknown token kind`；
> 非整数 kind 的负值拒 `negative token value`；不在 schema 且 < 1000 的谓词码拒 `unknown predicate code`）+
> `facts={"<code>":[[…]…]}`（只含程序引用到的事实表，键 = 谓词码十进制——非 schema 码或 `007` / `-1` 一类拼写拒
> `unknown fact predicate`；每行恰为该谓词的元数、值非负、整表按元组严格升序，各按 `facts <code> <i>` 点名）+
> `prelude`（前奏子句数，负值拒）+ `why` / `schema` 两个布尔；应答 `query.result`：`goals=[[goal,kind,sorts…]]`
> （0 查询 / 1 断言；列类别 0 node / 1 dir / 2 unit / 3 int / 4 sym / 5 set / −1 无约束）、`answers=[[goal,args…]]`
> （goal 序、元组升序）、`preds=[[code,sorts…]]`（每个程序谓词各位置推导出的类别，按码升序；有错误或空程序时为空——
> 步 2 加进 7.3.0 未发布的应答形，回标推导链结点的实参用）、`proof=[[goal,answer,node,parent,rule,pred,args…]]`（前序编号、根 parent −1、`rule` = 子句
> 下标或 −1 = 发送的事实、查询根 pred −1；`?-` 只在 `why` 时展开、断言违规恒展开；整棵装不下 `proofCap` 16384 就整棵
> 不出并计 `counts.proofTruncated`）、`errors=[[token,code]]`（1 语法 / 2 未知谓词 / 3 元数 / 4 类别 / 5 未绑定 /
> 6 不可分层 / 7 前奏重定义 / 8 聚合形 / 9 头部匿名；分阶段，第一个出错阶段报它的全部；有错即不求值）、
> `counts{rules,queries,asserts,strata,facts,derived,answers,violations,proofNodes,proofTruncated}`、`schema=[[code,arity,sorts…]]`
> 只在请求要时回显；记号 > 65536 或事实行 > 4,194,304 → 完整降级应答 `degraded:true, reason:"query_too_large"`
> （空表），求值中派生元组 > 2,097,152 → 同一降级应答且 `counts.derived` 给到达上限时的值。语义 = 分层否定与聚合
> （层规则 + SCC 负边检查）、逐层半朴素求值、每层惰性按掩码建索引、首条推导即出处；`Var = expr` 在 `Var` 已绑定时是比较、
> 比较两侧同类别（同类 id 可比大小）、算式只在整数上、除零使文字不成立、空 `count` / `sum` = 0、空 `min` / `max`
> 不成立（`CE.Query` 与 `CE.Query.{Contract,Cost,Schema,Syntax,Parse,Check,Check.Sorts,Check.Safety,Eval,Eval.Index,Eval.Join,Proof}`）。
> 无旋钮、无 fail 档、无条件位：`assert` 的违规数由面（`ce rules`）读成门。既有十二族字节零变化（152 对 golden 只动
> proto 字面与 hello 能力表）；新增 `contracts/fixtures/query/golden.ndjson` 八对（步 1 六对：前奏 + schema 回显 / 断言违规 /
> 带 `why` 的查询 / 语法 / 未绑定 / 不可分层；步 2 加算术 / 集合上的聚合两对）。旧核无此能力 = 测量侧具名降级「core offers no query/1 (pre-7.3.0)」
> （步 2 已接线：Rust `cli/src/query/wire.rs` 经 `corelink::judged::ask` 的能力门，缺席 = 文档里的具名未判决）。
> **7.2.0**（判决语言集上线，加性 minor，计划 v2.30 步 1，2026-09-24）：`scan.request` 与 `graph.request`
> 各加一个可选整数键 `judgedMask`——Rust 侧 `Lang::judged_mask()` 从 LANGS 表按 `scan_only` 列推出的位集
> （落码时 `0x7F` = 码 0..6；各语言随自己的步翻位，今日十三位 `0x17847F` = 码 0..6、10、15..18、20——纯散文臂 21 与哨兵 7 不在集内），ce 恒发。核此前把「lang 在判决集内」写死为 `lang ≤ 6`（`CE.Scan.Contract.namingShape` 与
> `CE.Graph.Contract.unresRow` 各一份常量）；自本版起两处同读 `CE.Wire.judgedLang`：`naming` 行与 `unres` 行的
> lang 位在 mask 内即合法，否则仍按行点名 `lang outside the judged set`。缺席 = `CE.Wire.legacyJudged` 127，
> 行为与 7.1.0 逐字节同；负值 / ≥ 2^63 按名拒绝（`judgedMask: negative` / `judgedMask: outside i64`），位序
> ≥ 63 的 lang 永不在集内。回显：`scan.result` 在 mask 上过线且未降级时携同值 `judgedMask`，`graph.result`
> 在上过线时恒携——Rust 两侧据此钉漂移（无回显 = 7.2.0 之前的核，按名拒绝）。判决字节零变化：既有 130 对
> golden 只有 proto 字面动；新增 scan 三对（16 mask 内 lang 15 判并回显 / 17 缺席拒 / 18 负值拒）与 graph
> 两对（25 mask 内 lang 20 判并回显 / 26 缺席拒）。此键是语言扩展（设计册 `docs/reference/language-expansion.md`）
> 的接线：新语言在各自的步翻 `scan_only` 位即入集，核不必再改。步 2（C / C++，同一未发布 minor 内加性）：核
> `CE.Graph.Cost.roleBits` 加第九行 `(8, 1)`——编译单元角色（Rust 侧 `ROLE_UNIT = 1 << 8`，`.c/.cc/.cpp/.cxx`，
> 设计册 D18）落在可执行位，请求不带该位时字节同前；步 5（HTML，同一未发布 minor 内加性）再加第十行 `(9, 4)`——资产角色（Rust 侧 `ROLE_ASSET = 1 << 9`：走查读到而索引不持有的文件——页面的 `src` / `href` / `link` 目标，样式表、脚本、图片；`nodes.rs` 按构造标出、`node_row` 单独发送）落在 dyn-referenced 位 4，此前该位没有生产者：样式表的 `url()`、脚本的取回、manifest 的图标是图看不见的引用，资产结点永不成候选，请求不带该位时字节同前；Rust 侧另有三件存储与配置事实、皆不过线：`store::KINDS`
> 追加 `include` 站点标签（GRAPH_REV 15 → 16）、clangd 的三个探名 `compile_commands.json` / `build/compile_commands.json` / `compile_flags.txt` 入解析器配置、`[graph.search_roots]`
> 入 resolve_key。步 5b-8（纯散文臂 `.txt`，同一未发布 minor 内，wire 零改动）：`verdict/1` 轴 2 的代码文件数改读「有位置行且不在
> `docFiles` 集内的文件」（`Score.hs` 的 `codeFiles`）——纯文本文件是 docdup 机会而不是结点，`docFiles` 自此可以点名一个没有位置行的
> 文件，7.0.0 条的 `nodes − docFiles` 是历史读法。步 7b（判决回迁，同一未发布 minor 内加性；v2.30 修正案 2026-09-24
> 用户裁「搬前两处，随 1.8.0」，2026-09-28）：① `erase.request` 加性可选表 `targets=[[pathId,start,end]]`——与 `rows`
> 一一对齐（行数不等按名拒 `targets: N rows for M fact rows`）；pathId 按路径首现稠密编号（名不过线）、`0/0` = 整文件、
> 否则 1 基闭区间；每类只能点名一种形（verbatim_doc 须为区间、t1_twin / dead_file 须为整文件）、半开与倒序按名拒、整表按键序
> （`[pathId,start,end]` 字典序不降，否则 `target i: out of key order`）；上过线且未降级时 `erase.result` 多一键 `kept`
> （与 `rows` 同长的 0/1 表）= 目标闭包的答案（`CE.Erase.Cost.keptRows`：可擦的整文件行拥有其路径、同路径区间行出局；
> 同一目标里可擦行按 `licence` 择富〔t1_twin 2 > dead_file 1 > verbatim_doc 0〕；无可擦行时按 `advisoryFirst`
> 〔dead_file > t1_twin〕；同类并列取最早行——键序因此是契约的一部分）；此前这套闭包住在 Rust `erase/mod.rs::close_targets`。
> 缺席 = 7.1.0 字节同、无 `kept`；ce 恒发（候选先按 path / span / 类名排序，故键序即渲染序），无 `kept` 的应答按名拒
> （「7.2.0 之前的核」）。② `structure.request` 加性可选表 `patternShapes=[[dirId,bits,count]]`（bits 0..127 = 词干的七位
> 事实：0 下划线 / 1 连字符 / 2 小写字母 / 3 大写字母 / 4 数字打头 / 5 首字母大写 / 6 不可分类〔空词干或非字母数字连字符下划线〕；
> `count ≥ 1`、按 `(dirId,bits)` 严格升序、越界按名拒 `shape bits outside 0..127`），核按 `CE.Structure.Shape` 的 STYLE 表
> 折成 `[dirId,code,count]` 分布再判 S1——此前分类住在 Rust `structure/tree.rs::pattern_code`；与 `patterns` 同上线按名拒
> （`patternShapes: rides beside patterns (one road)`）；上过线且未降级时 `structure.result` 回显 `patternShapes=<行数>`，
> ce 恒发形状表、不再发 `patterns`，无回显按名拒。golden：既有对不动，新增 erase 六对（9–11 闭包三例〔孪生胜死文件且同路径
> 区间出局 / 两行皆顾问时死文件的类别拒绝立 / 可擦孪生胜顾问死文件〕/ 12 行数不等 / 13 整文件类点名区间 / 14 键序）与 structure
> 三对（18 形状路与 1 号对同判并回显 3 / 19 双路拒 / 20 位越界拒）。③（2026-09-29）`scan.request` 加性表
> `events=[[row,seq,parent,pos,flags,aux,op…]…]`——每个单元的**结构事件流**：测量侧只按 LangSpec 表把单元里每个入类
> 结点前序列出（嵌套结构 / 扁平子句 / 只抬层的 lambda / 带标签跳转 / if 类 / let 链 / 圈复杂度结点与短路算子 / 布尔链根），
> `row` = 该单元的 cognitive 行下标（三条复杂度行须按 [3,4,5] 相邻乘车、值恒 0，否则按名拒 `row i: pre-judged complexity
> value (events ride)` / `complexity rows must ride as [3,4,5] triples`）、`seq` 单元内自 0 连续、`parent` 最近入类祖先的
> seq（−1 = 单元本身）、`pos` 0 头 / 1 体、`flags` 十三位（0 NESTING / 1 FLAT / 2 NEST_ONLY / 3 LABELLED_JUMP /
> 4 IF_KIND / 5 CHAIN / 6 CC_KIND / 7 CC_OP / 8 LOGIC_ROOT / 9 DIRECT〔树父即父事件〕/ 10 IN_ALT〔在父的 `alternative`
> 字段〕/ 11–12 if 的首个 alternative 子结点类别）、`aux` 链的操作数个数、尾列 = 布尔链根的算子序号；表按 `(row,seq)`
> 严格升序，是第七个计入上限的维度（`CE.Scan.overCap`；分块每事件一座，文件不跨块）。核按 `CE.Scan.Complexity` 从事件流
> 折出三数——白皮书的增量与嵌套罚〔else-if 由 DIRECT ∧ IN_ALT 推出、条件不抬嵌套 D31〕、圈复杂度的判定点、最大嵌套深度
> ——回执加性 `derived=[[rowIndex,value]…]`（每个单元三行、升序、递归增量之后；`cocBumped` 照旧回显且与 derived 的
> cognitive 行一致），Rust 只把值写回报告、无 `derived` 的应答按名拒（「7.2.0 之前的核把清零的行当测量值判了」）；此前三条
> 规则住在 Rust `scan/metrics/{cognitive,cyclo}.rs` 与 `scan/coc.rs`，本版删除。其余十四条拒绝按名（`CE.Scan.Events`：
> 行外 / 非 cognitive 行 / 负 seq / seq 不连续 / 父不在前 / pos 越界 / flags 越十三位 / 负 aux / 非链带 aux / 负算子 /
> 根无算子 / 算子无根 / 畸形行 / 非严格升序）。白皮书例题册 `contracts/fixtures/scan/whitepaper.ndjson`（38 行 = 六道
> 例题 + 递归锚 + 步 6 的 Java 9 / C 5 / C++ 8 / Lua 5 / R 4 行）成两半共读的夹具：Rust 半（`sonar_whitepaper.rs`）
> 钉事件（`CE_BLESS=1` 重写）并经核走到页边值，Haskell 半（`ScanEventsProps`）无解析器折到同一值。缺席 = 7.1.0 字节同、
> 无 `derived`（K16）。golden：新增 scan 八对（19 事件路三数回显 / 20 加 `callEdges` 的环记账落在 derived 上 / 21 预判
> 值拒 / 22 非三元组拒 / 23 畸形行拒 / 24 空表〔无事件的单元 (1,0,0)〕/ 25 seq 不连续拒 / 26 旧路无 `events` 字节同），
> 既有 144 对只动 proto。

> **2.0.0**（`hello_ok` 砍无读者的 `version` 字段）——daemon 协议自有台账，见
> [DAEMON.md](DAEMON.md) §1（其后每一次 daemon bump 只记在那里）。

## 1. 信封（envelope）

ce ↔ ce-core 的每条消息 = 一行 NDJSON（UTF-8，无 BOM，`\n` 结尾，binary-mode I/O）。
每条消息必带信封字段，其余字段由 `type` 决定：

```json
{"proto": "<SemVer>", "type": "<message-type>", ...}
```

- `proto`：协议版本，当前 **<!--ce:ver:proto#v-->10.2.0<!--/ce-->**（单一来源：`cli/src/corelink.rs::PROTO`
  与 `core/app/CE/Protocol/Version.hs::proto`，两处必须一致——core 侧由共享
  fixture 钉住，两侧相等由 `cli/tests/it/core_wire.rs::corelink_open_and_desync`
  的 PROTO 断言焊住）。
- 未知**额外**字段必须被接收方忽略（同 major 内前向兼容）。
- **载荷里的文本**（计划 v2.33 修正案 2026-10-04，§5.9-6）：请求可带测量侧从树上读到的文本（UTF-8 JSON 字符串：路径、说明符、配置值、
  单元键与名字、源文本片段），应答也可带文本；线只是同机 `ce` 与子进程 `ce-core` 之间的 stdio 管道，核不持久化、不记日志。
  各族开始带文本时在自己的 proto 步里带（旧整数键能并存一个 minor 时为加性，否则为断代），版本号由落码车道定；
  下方各族条目写的是它们当时的形（多为整数），在其族改形之前仍然成立。
- 未知 `type` → **`error` 应答**（0.2.0 起；此前实现以 hello 形状拒绝，属缺陷已修）：
  `{"proto","type":"error","id":<回显|null>,"code","message"}`，
  `code ∈ {unknown_type, bad_request, too_large, contract, internal}`——`internal`
  为第五席，2.3.0 同代的 Main.hs 异常屏障引入（挂账清零批 2026-08-17：纯判决
  计算内任何缺陷成为 error/internal 行而非进程崩溃，id 恒 null——计算死在可信
  回显之前；Spec `refusalProbes` 钉其 code 字符串）。core 侧在 JSON 解析
  **之前**先做行字节上限预检（9.0.0 起 128 MiB——2026-10-13 用户裁定：这一行是内存上限，核的峰值工作集实测是请求字节的
  21–25 倍〔`candidates/1`；`bags/1` 49 倍、`docpairs/1` 14 倍〕，见 PERF-BUDGET「v2.33 步 11b」；2.1.0 起 32 MiB，此前 1 MiB——2026-08-12 决策：
  唯一客户端是同机受信 daemon，而 graph 请求在 100k LOC 量级合法地 ~1 MB；
  真防护 = 各族容量护栏），超限即 `too_large`，不解析。
- **每条非 hello 消息的 `proto` 由 core 强制校验**（1.0.0 定稿修正，攻击评审 F8：
  0.x 实现只在 hello 协商，裸发/错 major 的请求曾被静默应答）：缺失或 major
  不符 → `error/bad_request`。hello 自身仍走 §2 协商应答（`accept:false` 更富）。
- `hello` 应答自 0.2.0 起带 `capabilities`（当前 `["hello","fourclass/2","graph/1",
  "clone/1","docdup/1","verdict/1","scan/1","structure/1","trend/2","erase/1","audit/1","tombstone/2",
  "similar/1","cancel/1","query/1","flow/1","merge/1","arch/1","tables/1","document/1","resolve/1",
  "candidates/1","rank/1","docpairs/1","moves/1","bags/1","relocate/1","cover/1"]`；fourclass/2 =
  2.0.0 的锚宽请求形状，7.1.0 加性 `declRem` / `declAdd` → `unitEdges`（能力名不变）——旧客户端探 /1 得缺席，响亮降级 L1 而非发不可解析的二元形状；
  graph/1 = M5-2 图族；clone/docdup/verdict = M5-3 三族，2.2.0 同批声明；scan/1 =
  ADR-008 P3 分级判决族，2.7.0 声明；structure/1 = M6 结构族，2.9.0 声明；
  trend/2 = M7.5b 趋势族，2.13.0 以 trend/1 声明、2.31.0 随 Theil-Sen 行为变化升 /2；erase/1 = M9 批 3 擦除谓词族，2.16.0
  声明；audit/1 = M9 批 7 会话审计族，2.24.0 声明；tombstone/2 = 墓碑残留族，6.6.0 以 tombstone/1 声明、10.1.0 随五列行升 /2；similar/1 = 同角色顾问族，6.7.0 声明；cancel/1 = 抵消式改动族（kind 0 / 4），10.2.0 声明；query/1 = 代码查询与架构规则族，7.3.0 声明；flow/1 = 函数内死代码族，7.4.0 声明；merge/1 = 克隆合并建议族，7.5.0 声明；arch/1 = 架构分析族，7.6.0 声明；tables/1 = 定义包族〔不是判决族〕，7.7.0 声明，同版 hello 应答加性 `tablesDigest`；document/1 = 文档族〔不是判决族〕，7.8.0 声明；resolve/1 = 引用阶梯查找族，8.1.0 声明；candidates/1 / rank/1 / docpairs/1 / moves/1 = W3 四族〔判决的前段〕，8.2.0–8.5.0 各一个声明；bags/1 = 同角色顾问的词袋〔similar 索引的前段〕，9.0.0 同版加性声明；relocate/1 = 重复写入类的搬移工序〔不是家族〕，9.1.0 同版加性声明；cover/1 = T1/T2 报告的选择〔克隆族的前段，不是家族〕，10.0.0 同版加性声明）——**纯信息发现**，接受/拒绝的唯一权威仍是
  §2 的 SemVer；能力缺席 = 客户端走 L1 并显式降级（A9f）。
- 客户端规则：应答 `type` 非预期或 `id` 不回显 = 失步 → 视为 L2 不可用，
  回退 L1 且降级可见——绝不给错答案，只给响亮的答案。例外只有一种：`error` 应答
  `code` 为 `too_large` 且 `id` 为 null——核在解析之前按行字节上限拒收，没有 id 可回显，
  只答这一行、不留状态，帧没乱——是具名拒绝，会话不作废（v2.33 遗留核查第 1 项；设计册
  `docs/reference/algorithm-track.md` §11 第 113 条）。测量侧按 `tables/1` 的 `limits.caps.line_bytes` 排每一族的请求
  （上文 9.0.0 同版补记）：整语料一遍（`candidates/1`、`docpairs/1`）与会话路（`resolve/1`、`bags/1`）发出之前量行，超了不发、
  按名拒绝；装包的族（`bags/1`、`moves/1`、lockstep 的 `clone/1` / `docdup/1`）按字节切。拒绝不是断链，只有帧丢了才算（`Link::is_broken`）。
- `fourclass.request`（2.0.0 形状，7.0.0 起 `dupSpans`，7.1.0 起可带声明两表）：
  `{"id","pairs":[{"i","rem":[[[行,hash,宽],…],…],"add":[…],"dupSpans":[[keyhash,起,止]],
  "declRem":[[keyhash,kind,起,止]],"declAdd":[…]}]}`——rem/add 为 L1 判 novel/deleted 的**显著**行按
  **run 分组**（run 结构=对齐产物，Rust 侧产出），hash = fnv1a(trim)，宽 =
  trim 后 alnum 计数（行事实，Cost.anchorFloor 的判定输入）；`dupSpans` =
  after 侧新出现重复的**顶层具名单元**每次出现的键哈希与跨度（堆叠证据，符号知识留在 Rust，
  仅整数过线——ADR-002 A6）；`i` 为**不透明的文件对键**：批内唯一、由客户端选定，
  接收方只拿它当 Map/Set 键，**绝不按它下标回查**（`CE/FourClass/Wire.hs:36` 的
  pIdx 自述 "an opaque pair index"；重复 `i` 由 `CE.FourClass.violation` 判
  `error/contract`——Anchor 的 (pair,run) 图会静默丢掉重复者的 run；跨匹配要求
  `i` 不同）。协议允许**稀疏**键；7.1.0 的生产者发送全部已度量对，空 leftover 对也可能是第二声明目的地，
  不得在判唯一性之前丢掉。`declRem` / `declAdd` 同生同死、覆盖整批，缺席与空表不同（上方 O48 条）。
  within-first 前置（同对 add∩rem 必空）由 core 在边界校验，违反 → `error/contract`。
- `fourclass.result`：`{"id","moved":[[i,出行,入行]],"blocks":[[源i,源行,宿i,宿行]],
  "suspicions":[[i,规则名]],"degraded"(,"reason"∈{bucket_cap})(,"unitEdges":[[源i,宿i,keyhash]]
  (,"unitEdgesDropped":true))}`——`unitEdges` 当且仅当请求带声明两表时在场；moved 为单调
  重分类 delta；blocks 为 ≥2 行站点证据（扩展/归因行只进 moved 不进 blocks）；
  suspicions 为 M4 判定规则点火记录（堆叠常数在 CE.FourClass.Verdict）。
- `graph.request`（2.1.0 起）：`{"id","nodes":[[lang,kind,roles]],"edges":
  [[src,dst,kind,rung]],"pos":[idx],"unres":[[lang,unresolved,total]],
  "symbols":[[node,visibility]],"unmentioned":[[node,vis,conv]],
  "mounts":[[node,private,total,bits]],"sccFloor":u64,
  "entities":[[node,id]],"deadPoint":{"files":[id],"dead":[id]},"deadBlock":mask}`
  （后三键 10.0.0：死文件门的输入，缺席 = 不讲状态、不拦）——稠密 0 基索引即
  节点身份，**无文本形物过线**（ADR-002 A6；6.2.0 的两张顾问表同律——候选名 `AdvisoryName`
  留在 Rust 侧，过线的只有整数）；节点行**三元组、单一合法元数**（5.0.0 起：
  pre-2.28 的 flags 列裁除，宽窄不对的行按**行下标**报 `node i: malformed row (need
  [lang,kind,roles])`；表级 `node rows: mixed arity` 随之退役）、边严格升序且去重、端点与
  pos 越界 → `error/contract`（边界契约由 core 机检）；`symbols` 是 4.1.0 起的可选导出面
  表——去重的 (节点, 可见性) 对、严格升序，核按 `Cost.exportVisBit` 读出导出节点并按
  `Cost.publicFlagBit` 或上 flags 位 0，判决码 2/4 由此首次可达；缺席或空表 = 字节不变。
  `unmentioned`/`mounts` 是 6.2.0 起的可选**顾问两表，同生同死**（只发其一 ⇒ `error/contract`
  具名配对拒绝，占校验 asum 最前）：`unmentioned` 按 `id` 投影严格升序、每行 `[node, vis, conv]`；
  `mounts` 全节点恒一行、`take 1` 投影升序、`private ≤ total`、bits bit 0 再导出目标 / bit 1
  包私有；两表各自析取项计价（`mountCap` 131072 / `unmentionedHardCap` 524288），节点净空不动；
  缺席 = 十键回复字节不变、dead 集不变（K16/K33）。`sccFloor` 是 6.4.0 起的可选环底（与 `verdict` 的 `cycleFloor` 同读一份 `[graph] scc_floor`；≥1 否则按名拒绝，上过线即在 `graph.result` 回显）。`unres` 行的 lang 按判决语言集校验——7.2.0 至 7.10.0 读请求键 `judgedMask`，8.0.0 起读核自己的语言表，带这个键的请求按名拒。
  `unres` 是 2.32.0 起的按语言站点
  台账，9.0.0 起必送（缺席按名拒 `unres: required at 9.0.0`，上文 9.0.0 同版收紧），是**判决输入**：每条 dead 行
  带置信列（`CE.Graph.Cost.confidence`）；总数 `unresolved_sites` 仍只进 Rust 侧报告与摘要行（请求体见
  `cli/src/graph/deadcode.rs` `GraphWire`，核侧 `core/app/CE/Graph/Contract.hs` `GraphReq`——4.1.0 符号表落地时随解码与边界校验自 `CE.Graph` 拆出）；
  超 `CE.Graph.Cost` 节点/边护栏 → `graph.result` 带 `degraded:true,
  "reason":"graph_too_large"`（绝不截断）。
- `graph.result`（语义 M5-2g 落地，穷举参照 harness 见 core/test/）：
  `{"id","dead":[[idx,verdict,confidence]]（9.0.0 起恒三列）,"reported":[[idx,verdict]],"fail",
  "pos":[[idx,indeg,outdeg,sccId,sccSize,reachIn]],"cycles":[[sccId,[idx]]],
  "roots":[[idx]],"under":[[dep,root]],"states":[[idx,state]],"blocked":[idx],
  (,"underDropped":true)(,"blockUnanswered":true)(,"deadNow":{"files":[id],"dead":[id]}),
  "counts":{"nodes","edges","kept"},"degraded"(,"reason"∈{graph_too_large})}`
  （`roots` 起的四键与三个可选键 10.0.0：`underDropped` 在依附对超 `underCap` 时、
  `blockUnanswered` 在声明了拦截而请求无比较点时、`deadNow` 在请求带 `entities` 时）——
  `dead` 只承载文件粒度判决，`reported` 承载 package/section 聚合判决；非降级时
  `fail` 当且仅当有被拦的文件（`blocked` 非空；10.0.0 第 5B 部分起，此前为 `dead` 非空），降级应答恒 true。两表 verdict ∈ {1 unref_private,
  2 unref_public, 3 unreach_private, 4 unreach_public}（入度×可达两轴 + 公私隔离）；
  判定旋钮全在 `CE.Graph.Cost`：`minRung`(=5，边计为引用的 rung 上限)、
  `entryMask`(=126，flags 位 1-6 为入口根；位 0 exported 有意不入——公私是判决轴
  不是活性声明)、`sccFloor`(=2，环报告的最小 SCC)；kept = 去重后被判定采用的边数。
- **M5-3 三族（2.2.0 同批声明，桩期对一切输入回 `error/contract`；契约形状 =
  设计定稿卷一 §2.2，各族判决批落地时在此就地实体化并重生成 golden）**：
  - `clone/1`（判决落 T3 批）：request 携后序树
    `{"trees":[{"lab":[Int],"lld":[Int]}],"pairs":[[i,j]]}`（`lld[i]` = 最左叶后代
    后序下标，`0 ≤ lld[i] ≤ i` + 后序可重建性机检；pairs 严格升序去重、端点在界内）；
    result 回原始 `ted` 与规模不回比值，2.5.0 起并回加性 `verdicts` 布尔数组
    （每 score 行一位，`CE.Clone.Cost.cloneDecides` 的输出——上报集的唯一权威）；
    `degraded.reason ∈ {clone_too_large}`。
  - `docdup/1`（判决落 docdup 批）：request 携**升序去重 shingle 哈希集**
    `{"sets":[[u64]],"pairs":[[i,j,verbatimRun]]}`（集合非序列——token 流不跨进程，
    ADR-002 A6；逐字 run 在 Rust 算好只过整数）；result 回 `[i,j,inter,union]`，
    2.5.0 起并回加性 `verdicts` 数组（`CE.Docdup.Cost.dupVerdict` = Jaccard 半
    ∨ verbatim 半的全析取——run 过线正是为让 core 持有全部判决输入）；
    `degraded.reason ∈ {docdup_too_large}`。
  - `verdict/1`（判决落 score 批）：request 携三信号事实表 + `baseline` 原样字节
    （Rust 不解释，ADR-008 反抢跑），10.0.0 起并恒带范围律的四张表——`contSpans`（与
    `continuous` 逐行对齐的 `[file,lo,hi]`，宇宙外为 -1）、`dupSpans` `[file,lo,hi,kind]`、
    `refLines` `[src,dst,line]`、`proseLines` `[file,lines]`（`CE.Verdict.ExtentRows`），
    2.6.0 起并可携加性 `dedup`
    `[blocks,budget]` 对（第二棘轮判决输入，`ce dedup --check` 专用），6.1.0 起并可携
    加性 `symbols`:`[[u,visibility]]`——**与 graph/1 同一张导出面表**，只改按 tier 宇宙
    下标；核按 `Graph.Cost.exportVisBit` 读出导出集并给 `Pos.pFlags` 置 `publicFlagBit`，
    join 格的 `publicGuard`（RG10）自此在生产态可点火；缺席或空表 = 字节不变；
    result 回判决四码 + `reasonBits`/`legsMask` 自陈 + 棘轮集合 delta，
    2.8.0 起并回生效 `weights` 表与 `ratchet.failed` 持名条件表；
    5.1.0 起 request 并可携标量指纹与 `classKnobs` 码 3（该类自己的棘轮容差，行数绝对值）；
    6.0.0 起该标量名 `knobsDigest`、覆盖**整份解析后的配置**（O39 起为其规范化有效旋钮集），`ratchet.failed` 的持名条件为
    `knobs_digest`，`newBaseline` 在指纹到场时加同名键（**缺席而非 null**——出厂默认配置的仓字节恒等）；
    `degraded.reason ∈ {verdict_too_large}`。
  - `scan/1`（2.7.0，判决与声明同批）：request 携测量行 `{"rows":[[code,value]],
    "naming":[[lang,style,upper,under,test]]}`（码 0..6，主体名/路径不过线；naming 自 2.30.0
    由 ce 恒发、与码 6 行逐位对齐，9.0.0 起必送（缺席按名拒 `naming: required at 9.0.0`，上文 9.0.0 同版收紧）；行内 lang 按判决语言集校验——7.2.0 至 7.10.0 读请求键
    `judgedMask`，8.0.0 起读核自己的语言表，带这个键的请求按名拒）+ 调用弧 `callEdges=[[from,to]]`（6.5.0，
    两端都是 cognitive 行下标）+ 结构事件表 `events=[[row,seq,parent,pos,flags,aux,op…]]`（7.2.0 ③，9.0.0 起必送，三条
    复杂度行清零乘车、核折出三数）+ 可选 `grades` 覆盖 `[[code,warn,fail]]`
    + 规则包两键（3.2.0）：`rowClasses`（与 rows 逐位对齐的 classId）与 `gradeOverrides`
    `[[classId,code,warn,fail]]`（码 ∈ {0,1,4}，回复原样回显）
    （fail 0=无硬线、fail==warn=合法单线配置、码严格升序）+ 围栏键 `knobsFence`（6.4.0，9.0.0 起必送：`null` = 无基线未围、`[current,recorded]` 两摘要各 u64 或 null）；result 回
    `{"levels":[0|1|2 逐行],"counts":{rows,warns,fails},"fail",生效 "grades" 全表,"failed":[名…],"cocBumped":[[rowIndex,值]]（弧上过线）,"derived":[[rowIndex,值]]（事件上过线，每单元三行）}`（`failed` 具名序 `hard_line, knobs_digest, degraded`，9.0.0 起每次都在、降级应答也在；`fail ⇔ failed ≠ []`）；
    `degraded.reason ∈ {scan_too_large}` 且自带 fail=true。

## 2. SemVer 协商规则

- **major 不同 = 拒绝**：应答 `accept:false` + `reason`，调用方报错退出。
- minor/patch 不同 = 接受（新字段走"忽略未知字段"规则）。
- **schema 不兼容变更**（删字段/改字段形状）必须 bump major，并同步更新两侧实现 +
  fixtures；major 不同按上条拒绝。
- **分数语义迁移**（轴语义/阈值/量纲）可随 minor，但 release notes 必须声明
  score migration。
- **信封常数变更**（行字节预检、错误码/reason 词汇扩充）：放宽 = minor（旧客户端
  照常工作），收紧 = major；变更必须在 §1 就地改写并注明日期与依据（2.1.0 的
  32 MiB 放宽为首例）。

## 3. Fixtures 约定

- `fixtures/handshake/`：wire golden（请求行 + 期望应答行交替；`hello-ok` 握手、
  `wire-errors` 错误应答），Rust（`cli/tests/it/core_wire.rs`）与 Haskell
  （`core/test/Spec.hs`）**逐字节**共同消费——同一份文件，防两侧实现漂移。
  字节比较可靠因为 freeze 钉 `aeson +ordered-keymap`（键序确定）。
- **request 行的 proto 有意滞留（2.2.0 立场声明，M5-3a；每次 major 重锚）**：2.2.0 翻批只重写
  reply 行、request 行留在 2.1.0；此后每次 major 都把全部 request 行随之机器重写
  （3.0.0 / 4.0.0 / 5.0.0 / 6.0.0 / 7.0.0 / 8.0.0 / 9.0.0 / 10.0.0 各一次），minor 之间有意滞留——今日锚在 **<!--ce:ver:anchor#v-->10.0.0<!--/ce-->**
  （<!--ce:count:golden_requests#digits-->432<!--/ce--> 行，server 恒答 <!--ce:ver:proto#v-->10.2.0<!--/ce-->）——它们是"minor 偏斜
  必须被接受"（§2：minor/patch 不同 = 接受）的**常设回归 fixture**。后人把
  request 行"修"成与 server 同版 = 删除该回归覆盖，禁止；新增 fixture 的
  request 沿用当前 major 锚（今日 <!--ce:ver:anchor#v-->10.0.0<!--/ce-->；唯 `handshake/hello-ok` 的握手 request 随
  server 走 <!--ce:ver:proto#v-->10.2.0<!--/ce-->）。这组「行数/锚/答版」三元组里，行数与答版是派生值——行数由 `contracts/fixtures/*/golden.ndjson` 数出、答版即 `PROTO`，两者都以 chip 落在本页；锚是手写常量（`cli/tests/it/facts/ver.rs::ANCHOR`），每逢 major 随请求行一起重锚并复核。
- `fixtures/hook-payloads/`：Claude Code `PreToolUse(Edit|Write)` 的**实测** stdin
  dump（官方文档无逐字示例，ADR-007 ⚠️ 项）。采集方式见该目录 README。
- fixture 变更 = 契约变更，走 §2 规则。

## 4. 工具链锁定（M0 验收项）

| 组件 | 锁定 | 载体 |
|---|---|---|
| Rust | <!--ce:tool:rust#v-->1.94.1<!--/ce--> | `rust-toolchain.toml`（仓库根） |
| GHC | <!--ce:tool:ghc#v-->9.14.1<!--/ce-->（LTS） | CI `ghc-version` + 本文件 |
| 依赖快照 | cabal freeze | `core/cabal.project.freeze`（378fe40 入库，2026-08-07；升级依赖时 `cabal freeze` 重生成） |
| 协议 | <!--ce:ver:proto#v-->10.2.0<!--/ce--> | §1 所列两处常量 |
| daemon 协议 | <!--ce:ver:daemon#v-->2.6.0<!--/ce--> | [DAEMON.md](DAEMON.md) + `cli/src/daemon/proto.rs::DAEMON_PROTO`（形状 golden：`fixtures/daemon/`；反引号拼写无入边——dogfood deadcode 门在 CI 首点火即抓获，链接语法即活化） |
