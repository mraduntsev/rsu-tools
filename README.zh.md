# rsu-tools

> **项目仍在开发中。** 此处发布的版本是 `0.1.x` 快照：窗口和命令行只在测试过的
> 导出文件上工作；命令集合和输出形式可能随时改变；程序生成的文件在依赖之前应先
> 阅读。软件按 MIT 许可“按现状”提供，不保证适用于特定结构、特定建筑或特定的一组
> 导出文件。离开办公室的文件由签署它的工程师负责。

英文：[README.md](README.md) · 俄文：[README.ru.md](README.ru.md)

读取结构分析模型的导出文件，并写出一份设计人员可以交付的报告：关于荷载组合
控制值的 `.docx` —— 每个峰值出现在哪里、属于哪个组合、由哪个构件承受。

不启动分析程序，也不修改模型：导出文件就是全部接口。报告写入数据文件夹旁边的
`отчеты/`，而不是其内部 —— 否则第二次运行会把自己的输出当作输入。

产品是窗口：设计人员在窗口中选择文件夹、生成报告并打开它。命令行是同一个引擎，
供没有窗口的调用方使用 —— 持续集成运行或另一个程序。它不是第二个产品。

本版本没有按标记拆分工作簿（`.xlsx`）：报告是唯一的输出。

## 窗口

选择文件夹之前的窗口。这里也显示将从工作簿中读取什么。

![选择文件夹之前的窗口](docs/screenshots/window-empty.png)

报告组成与文档信息。轴力峰值排在最前：这是设计人员最先核对的数值。

![报告组成与文档信息](docs/screenshots/window-report.png)

报告已生成：文件名、其中包含的内容，以及「打开」和「在文件夹中显示」按钮。同一界面的
深色主题，由「视图」组中的「主题」按钮开启（界面文字为俄文，按钮依次为
`Открыть`、`Показать в папке`、`Вид`、`Тема`）。

| 浅色主题 | 深色主题 |
|---|---|
| ![已生成报告](docs/screenshots/window-built.png) | ![已生成报告，深色主题](docs/screenshots/window-built-dark.png) |

全部六张截图，三个状态、两种主题，都放在 `docs/screenshots/` 中：`window-empty.png`、
`window-report.png`、`window-built.png`，以及同名加 `-dark` 的版本。

## 构建与运行

```bash
cargo build --release
cargo run --release --bin rsu-tools            # 窗口
cargo run --release --bin rsu-tools-cli -- version
```

适用于 Windows（x64 和 x86）、Linux（x64）与 macOS（arm64 和 x64）的预编译归档
附在仓库的标签上。

## 命令行

| 命令 | 写出的内容 | 当前状态 |
|---|---|---|
| `read --data <DIR>` | 不写文件；打印在文件夹中找到的内容 | 可用 |
| `extremes --data <DIR>` | 不写文件；打印控制值与各列的汇总 | 可用 |
| `report --data <DIR> [--out <DIR>] [--name <NAME>]` | `.docx` | 可用 |
| `run --data <DIR> [--out <DIR>] [--name <NAME>]` | `.docx`，并在 stderr 给出汇总 | 可用 |
| `mcp --automation-read-root <DIR> --automation-write-root <DIR>` | 自动化接口 | 退出码 `3`：尚无工具 |
| `version` | 版本号 | 可用 |

不给 `--out` 时，报告写入数据文件夹旁边的 `отчеты/`；不给 `--name` 时，标题为
`экстремумы_РСУ`。

## 目录结构

```
crates/core         数字：逗号、千位、无数据时用破折号
crates/config       输入和输出所在的位置
crates/model        节点与杆件
crates/xlsx         读入工作簿，输出表格
crates/extremes     控制值与统计
crates/report       文档
crates/engine       整个运行流程
crates/ui           调色板、文本、界面
apps/rsu-tools      窗口
apps/rsu-tools-cli  命令行
```

## 许可证

MIT，见 `LICENSE`。
