//! Runtime help localization (M8-G3b): under zh the built Command's
//! about/help strings are swapped from the lookup below — the
//! English surface stays the derive's own doc comments (zero
//! normalized tokens by construction). The zh side travels as ONE
//! tab-separated literal: the tuple-table first cut T2-matched two
//! unrelated data tables in the corpus (the GHC boot table's module rows,
//! notice_gate's census rows) — under literal abstraction any
//! homogeneous tuple list matches any other, so the data is one
//! token instead. The completeness test at the bottom is the
//! charter's G3 acceptance: a missing zh entry is red, a dead key
//! is red. clap's own framework vocabulary (error:, Usage:, Print
//! help) stays English — the FAIL/pass stance applied to the parser.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Read `--lang` straight off argv (both `--lang zh` and `--lang=zh`)
/// — the pin must land before clap builds the Command, or the help
/// text could not switch on the same invocation. The clap arg on
/// main_cli.rs's `Cli` still declares, documents and validates the flag.
pub(crate) fn lang_from_argv() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1).cloned())
        .or_else(|| {
            args.iter()
                .find_map(|a| a.strip_prefix("--lang=").map(str::to_string))
        })
}

/// `key<TAB>zh` per line. Keys: `ce` = root about, `ce.lang` and
/// `ce.core` = the global flags, `<cmd>` = a subcommand's about, `<cmd>.<arg id>` =
/// an arg's help, and `judge.<arg id>` = the shared JudgeArgs flag
/// set's ONE authority, consulted when the command names no key of
/// its own (see zh_help).
const ZH_TSV: &str = "\
ce	CodeEraser — 消除 LLM 引入的代码与文档熵
ce.lang	控制台语言（优先于 CE_LANG 与项目 ce.toml 的 `[ui] lang`）
ce.core	ce-core 可执行文件路径（默认：CE_CORE_BIN、与本二进制同目录的 ce-core、再 PATH）
judge.root	要分析的目录（默认当前目录）
judge.db	索引数据库路径（默认 <root>/.ce/index.db）
doctor	环境与项目健康：ce-core 握手、定义包、项目状态行、降级计数（绝不启动守护进程）；握手与定义包两者都成立才退 0，否则退 2
doctor.root	要报告的项目根（默认当前目录）
scan	度量尺寸 / 复杂度 / 可读性指标；级别由核分级
scan.path	要扫描的目录（默认当前目录）
churn	时间维度指标：追加对重写、窗口改动、共变对（仅报告；联判消费之）。默认窗口需数分钟——逐提交一个 git 子进程、逐触及文件一次 blame；进度走 stderr
churn.root	仓库根（默认当前目录）
churn.days	历史窗口天数
graph	依赖图子系统：--sites 列出引用站点（不做解析）；--mentions 刷新提及语料宇宙并报其头部；存活性判决在 `ce deadcode`
graph.root	要分析的目录（默认当前目录）
graph.sites	列出引用站点
graph.mentions	刷新提及语料宇宙（树中每个可能引用到名字的文本文件）并报告其内容
deadcode	在缓存引用图上判决存活性：阶梯的边，核的四路判决，无引用文件按根分组（每个文件的状态与门的答复），以及符号层顾问（无他文件拼写其名的声明——永不判决）
deadcode.root	要判决的目录（默认当前目录）
deadcode.db	索引数据库路径（默认 <root>/.ce/index.db）
deadcode.check	有无引用文件处于 [deadcode] block 列出的状态即退出 1（被拦的是这些文件中的根）；判决本身降级、或声明了 block 而 ce-baseline.json 没有比较点即退出 2；未声明时无引用文件只列出、不拦
clone	T3 近似克隆判决：经核 clone/1 的树编辑距离；--units 改为列出缓存单元宇宙
clone.units	改为列出单元宇宙而非判决
docdup	文档重复判决：对缓存活段经核 docdup/1 精确 Jaccard
docdup.check	任一重复被报告即退出 1（CI 自食门）
join	三信号联判：相似度 + 图位置 + 单元改动，文件与单元两层（仅报告）。代价 = 一个改动窗口加一次全量索引，需数分钟；进度走 stderr
join.days	改动窗口天数
structure	树尺度结构判决：熵、判轴与发现，经核 structure/1（仅报告）
structure.deep	同时按目录卷积克隆块与死单元并判 S6 冗余轴（会跑去冗普查与存活判决；缺省 = 该轴诚实未判）
structure.days	按此 git 窗口天数判 S5 文档陈旧轴（所引代码晚于文档最后编辑而变；缺省 = 该轴诚实未判）
structure.split_candidates	为每个越过冻结软线的判决文件计一次拆分价：给出最优缝与 ROI，或以数字说明文件为何内聚的豁免
trend	主线历史上的分数轨迹：逐提交绝对检查分，缓存于索引，可重建。每个未缓存提交都是临时工作树里的一次完整 check——冷跑请用 --batch 限量；进度走 stderr
trend.commits	主线窗口：最新 N 个第一父提交
trend.batch	每次运行至多测量这么多未缓存提交（缺省 = 全部；GUI 传小批量以显示进度）
similar	同角色顾问：与某个单元（或一段文本）最相似的单元，按核在 similar/1 上给的排序与角色位，读索引里的词袋；--widen 加 PPMI 联想视图（只当顾问，永不判决）
similar.at	持有 `file:line` 的单元（路径相对根目录）
similar.text	自由文本：其词作为名字与文档证据（无形状无被调者，核给的角色位保持为假）
similar.unit	按键指定单元（`name/arity`）；二义的键按名拒绝
similar.widen	加联想视图：PPMI 扩展查询才到达、裸查询没到的候选，打标
query	代码查询：用 CE Datalog 对索引里的事实（文件、引用、单元、克隆、提及、路径类）提一个问题，由核的 query/1 作答，--why 时每个答案带推导链；程序错误退出 2（仅报告）
query.body	问题：一条查询体（如 `dead(F)`；`?-` 与结尾的 `.` 可省）；除非 --prelude 否则必填
query.why	每个答案带推导链（违规恒带）
query.file	问题所叠加的规则文件（缺省 = `[rules] file`，否则仓根存在的 ce.rules）
query.prelude	打印内置前奏；ce.toml 声明了 `[rules.pack]` 时再打印核渲染出的规则包程序；然后退出
rules	架构规则当门：规则文件（仓根 ce.rules 或 `[rules] file`）里每条 `assert` 由核的 query/1 判决，每条违规带见证与推导链；有违规退出 1，程序错误退出 2
rules.file	要判决的规则文件（缺省 = `[rules] file`，否则仓根的 ce.rules；不存在 = 只判 `[rules.pack]` 的断言，没声明则零断言）
rules.why	查询答案也带推导链
flow	函数内死代码（不可达语句、死存储、未用局部量与形参），由核的 flow/1 判决；--check 是它自己的门，在 `[flow] tier` 为 deny 时生效（从不进 `ce check`）；未用形参永远只当顾问
flow.check	`[flow] tier` 为 deny 且存在被判决的发现时退出 1（未用形参只当顾问，永不计入）
flow.kind	只显示这些种类，逗号分隔：须是核的 flow 目录列出的种类；目录里没有的名字会被拒绝，并列出目录。计数照全量报
merge	克隆合并建议：每个克隆组（T1/T2 族、T3 对）由核的 merge/1 做反统一——合并后函数的参数、保留的成员、省下的行数、可行与否及原因（只当顾问，永不判决）
merge.group	控制台只印这一组（文档里的组号）；JSON 文档永远整份
arch	架构分析：目录分层与拆开目录环所需切的边、文件簇与不在本簇多数目录里的文件、各目录的扇入 / 扇出 / 不稳定度，--impact 时给出一处改动波及的文件——由核的 arch/1 判决（只当顾问，永不当门）
arch.impact	追踪依赖这个文件的文件（相对根目录；可重复）
erase	确定性两段式擦除：经核 erase/1 只计划可证安全消除的行；默认演练
erase.apply	真正擦除计划所列内容（要求 git 仓库、干净工作区、目标未变；默认为演练）
erase.check	门模式：计划含任何可擦行即退出 1（本仓库以此自净）
erase.log	读已执行擦除的审计轨迹（.ce/erase-log.ndjson）而不做计划；有读不出的行即退出 1
check	棘轮门：对 ce-baseline.json 判决仓库 — 棘轮或 --fail-under 地板，任一独立可判负；给子目录只限定测量范围（不落盘任何东西）
check.days	改动窗口天数（省略 = 改动表保持为空）
check.fail_under	分数落在此千分比地板之下即判负
check.roast	在控制台判决后附一行毒舌评语（彩蛋）
baseline	把核的 newBaseline 落盘为 ce-baseline.json，只在项目根。三种具名动作：无 — 违规集只准缩；CE_ACCEPT_FENCE=1 — 仅成立围栏条件（knobs_digest、rows_dropped）时按声明旋钮重钉；CE_ACCEPT_BASELINE=1 — 按当前树重立，唯一能建立缺失文件的动作。降级判决绝不落盘
baseline.days	改动窗口天数（省略 = 改动表保持为空）
dedup	经 winnowing 指纹索引检测 T1/T2 克隆
dedup.path	要索引的目录（默认当前目录）
dedup.db	索引数据库路径（默认 <path>/.ce/index.db）
dedup.min_tokens	报告阈值（归一化记号数；默认 winnowing 保证阈值 50；配合 --check 只准默认或更紧）
dedup.min_distinct	多样性地板：互异记号数更少的块被抑制（默认 7，实测校准；0 关闭；配合 --check 只准默认或更紧）
dedup.check	只缩棘轮：克隆块超过 ce.toml [dedup] 预算即退出 1（比较即核的判决；判决降级则拒绝把门，退出 2）
daemon	前台运行按项目守护进程；通常由 `ce ping` / 钩子探针惰启
daemon.root	要服务的项目根
ping	经项目守护进程往返一次 ping（会惰启它）
ping.root	项目根（默认当前目录）
probe	PreToolUse 廉价门：从 stdin 读钩子信封，探守护进程，按 ce.toml [guard] 发权限决定；墓碑类与函数内死代码类各按自己的 [tombstone] tier、[flow] tier 判决，禁用残留类的每种按自己的档位判决（[cancel.kinds]、[cancel] tier 或出厂值）
probe.hook	钩子模式：从 stdin 读 JSON 信封（必带）
settle	PostToolUse 腿：从 stdin 读钩子信封；请已在运行的 daemon 在共享索引里重测刚写下的文件（从不启动 daemon）；本会话的 PreToolUse 对同一次工具调用答过 ask 时，记下工具已跑。从不出声
settle.hook	钩子模式：从 stdin 读 JSON 信封（必带）
prompt	UserPromptSubmit 腿：从 stdin 读钩子信封；把提示里要求删除或避免的名字只记成指纹（键与计数，从不记文字）。从不出声
prompt.hook	钩子模式：从 stdin 读 JSON 信封（必带）
audit	Stop 审计：净行数 + 触及改动文件的重复块 + 墓碑残留（按其档位 / 预算）+ 禁用残留（每种按其档位、全类一个预算）+ 同角色顾问行；仅 deny 判决越预算时拦停，否则向用户说一行小结（systemMessage）
audit.hook	钩子模式：从 stdin 读 JSON 信封（必带）
health	SessionStart 健康行 + 守护进程预热
health.hook	钩子模式：从 stdin 读 JSON 信封（必带）
precommit	pre-commit 门：暂存净行数、触及的重复、暂存集上的墓碑残留类与禁用残留类（deny 档触重、或墓碑类或某种 deny 档的禁用残留越预算即退出 1）。FAIL-OPEN：核不可达、或读不了 ce.toml 时报跳过并退 0——缺核也放行的 CI 门
precommit.root	仓库根（默认当前目录）
commitmsg	commit-msg 门：`ce precommit` 再跑一次，把 git 交给钩子的提交说明文件当作多一个面——在说明里把被删的名字论证掉，与 README 里一样是墓碑残留（feed 与拒绝句记为 COMMIT_EDITMSG:行）。接法：.git/hooks/commit-msg 里跑 `ce commitmsg \"$1\"`；PR 正文存成文件即同一个面（CI 配方，不是钩子）
commitmsg.file	提交说明文件（git 的 `$1`）；其注释行不计
commitmsg.root	仓库根（默认当前目录）
mcp	stdio 上的 MCP 服务器：每个判决家族的只读报告面，外加本机与本构建自己的诊断面——无一能写
mcp.root	工具作用的项目根（默认当前目录）
eject	卸载项目状态：.ce/、基线、钉扎件（默认试运行）
eject.root	要卸载的项目根（默认当前目录）
eject.yes	真正移除（默认试运行并点名每个目标）
update	检查新发布版本（退出码 0 已最新 / 1 有更新 / 2 未知）；--yes 就地替换 ce 与 ce-core，逐项对照发布提交自带的 SHA256 pin——插件或 cargo 所有的副本不动（各自有自己的更新路）；带 --yes 时：退出码 0 已更新或本就最新，2 未放置任何文件
update.yes	下载并落位已校验的二进制（默认只报告）
update.installer	配合 --yes：另把已校验的 GUI 安装器存到临时目录并打印路径（运行它由你点击）
setup	把本机的 Claude Code 接到插件上（在 `release` 引用处注册 marketplace + 安装），并说明本二进制所在目录是否在 PATH 上；安装包会调用它，AppImage / dmg 用户装后跑一次；--unwire 只移除它自己加的。退出码 0 已接线（标记写不进去时同一行说明）或已拆除 · 5 已注册、保留并刷新 · 10 没有 Claude Code · 11 marketplace 注册失败 · 12 安装失败，或 --unwire 时拆除失败 · 13 提权账户不是登录用户（什么都没做）
setup.unwire	只移除上一次 `ce setup` 加的东西（以其标记文件为凭）；你自己做的注册永不触碰
setup.marker_dir	存放 `claude-plugin-wired` 标记的目录（默认：本二进制所在目录——安装包的 $INSTDIR）
";

fn zh_map() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| ZH_TSV.lines().filter_map(|l| l.split_once('\t')).collect())
}

/// One arg's zh help: the command's own key, else the shared
/// `judge.<id>` fallback. JudgeArgs is flattened into NINE commands
/// and the table carried a private copy of each of its help lines
/// per command — twenty-one strings, and every copy of --core had
/// dropped the resolution order (CE_CORE_BIN, sibling, PATH) the
/// English derive states once. `--core` has since become a global
/// flag of the process (`ce.core`, localized on the root).
fn zh_help(m: &HashMap<&'static str, &'static str>, cmd: &str, id: &str) -> Option<&'static str> {
    m.get(format!("{cmd}.{id}").as_str())
        .or_else(|| m.get(format!("judge.{id}").as_str()))
        .copied()
}

/// Swap every about/help to zh off the lookup. Each subcommand is
/// touched exactly once (clap re-appends on mutation, so a second
/// pass would scramble the listing order); a lookup miss is a no-op
/// here — the completeness test below is the enforcement.
pub(crate) fn localize(mut cmd: clap::Command) -> clap::Command {
    let m = zh_map();
    cmd = cmd
        .about(m["ce"])
        .mut_arg("lang", |a| a.help(m["ce.lang"]))
        .mut_arg("core", |a| a.help(m["ce.core"]));
    let subs: Vec<(String, Vec<String>)> = cmd
        .get_subcommands()
        .map(|s| {
            let args = s
                .get_arguments()
                .filter(|a| a.get_help().is_some())
                .map(|a| a.get_id().to_string())
                .collect();
            (s.get_name().to_string(), args)
        })
        .collect();
    for (name, args) in subs {
        cmd = cmd.mut_subcommand(&name, |mut sc| {
            if let Some(zh) = m.get(name.as_str()) {
                sc = sc.about(*zh);
            }
            for id in &args {
                if let Some(zh) = zh_help(m, &name, id) {
                    sc = sc.mut_arg(id.as_str(), |a| a.help(zh));
                }
            }
            sc
        });
    }
    cmd
}

#[cfg(test)]
#[path = "../tests/unit/main_lang.rs"]
mod tests;
