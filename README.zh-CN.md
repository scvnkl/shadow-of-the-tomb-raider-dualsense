# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · **简体中文**

**[下载 Windows 版 · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad 在 Windows 上提供 DualSense 操控、PlayStation 按键图标、振动和自适应扳机功能。程序直接读取 DualSense 的输入，游戏端识别到的是虚拟 DualShock 4 手柄。自动启动使用 **Epic Games**，不会修改游戏目录。

## 首次启动

1. 下载 **TombPad-Windows.zip**，右键点击压缩包，选择 **全部提取**。请将随附的 DLL 和 TombPad.exe 保存在同一目录。
2. 通过蓝牙或 USB 连接 DualSense。关闭 DS4Windows、DSX 等其他手柄映射程序。
3. 双击 **TombPad.exe**。它会连接已运行的游戏，或通过 Epic 启动游戏。请保持窗口打开。如果使用其他商店的版本，可以先启动游戏，也可以使用 `--wait` 参数运行程序，再手动启动游戏。

**仅首次使用时需要。** 完整操控功能需要 [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0) 驱动。已安装则跳过此步骤。连接失败时，TombPad 会询问是否打开官方发布页。该驱动已停止维护，安装需要管理员权限。如决定使用，请从 **Assets** 下载并运行安装程序，按提示重启电脑，然后重新打开 TombPad。压缩包中不含驱动，程序也不会自动安装驱动。

## 自适应扳机

按住 **L2** 瞄准。松开 **L1** 后，用方向键选择 R2 的扳机模式。

| ↑ 弓 | ↓ 手枪 | ← 霰弹枪 | → 步枪 |
| --- | --- | --- | --- |
| 拉力逐渐增强 | 短行程 | 较强阻力 | 脉冲 |

在菜单中使用方向键也可能切换模式。回到游戏后，再按一次所需的方向键即可。效果取决于你的操作，TombPad 无法读取弹药余量、命中情况或当前武器。

## 常见问题与卸载

- 如果出现重复输入，请关闭其他手柄映射程序。若使用 Steam，请为本游戏禁用 Steam 输入。如果游戏已能通过 USB 直接识别手柄，可使用无需 ViGEmBus 的**仅扳机效果**模式。
- 在解压后的目录中打开终端，运行 `.\TombPad.exe --menu`。选择 **2** 等待游戏启动，**3** 测试扳机，**4** 关闭扳机阻力并保留操控，**5** 仅启用扳机效果，**6** 重置扳机。
- 卸载时按 **Ctrl+C** 退出程序并删除 TombPad 文件夹。仅在其他程序都不需要 ViGEmBus 时，才通过 Windows 设置卸载该驱动。

本工具为非官方 Windows 程序，未经数字签名。已使用标准版 DualSense 通过蓝牙测试，测试环境为 ViGEmBus 1.17.333.0 和 Epic Definitive Edition 492.0_64。尚未实测其他商店版本及 USB 连接。压缩包中不含游戏文件。

[从源码构建（英文）](README.md#build-from-source)
