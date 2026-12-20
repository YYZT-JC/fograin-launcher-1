# 雾雨启动器 · Fograin Launcher

[![CI](https://github.com/crystelf/fograin-launcher/actions/workflows/ci.yml/badge.svg)](https://github.com/crystelf/fograin-launcher/actions/workflows/ci.yml)

## 功能

- **版本安装**：正式版、快照、远古版本，共享 `versions/`、`libraries/`、`assets/`。
- **加载器**：Fabric、Quilt、Forge、NeoForge、OptiFine。Android 端通过内置 JVM 运行安装器处理器；Forge/NeoForge 可直接安装，启动适配仍在进行，Fabric/Quilt 可直接启动。
- **Java 运行时**：自动发现系统 JDK；缺失时按 Mojang 官方目录下载托管运行时（可关闭）。Android 内置 Java 21，覆盖 1.20 及以上的全部版本，并可在运行时页下载 Java 17。
- **实例**：独立游戏目录、内存/JVM 参数/分辨率覆盖、导入外部 `.minecraft`。
- **账户**：离线账户、第三方 Yggdrasil / authlib-injector 登录，多角色切换；离线名称支持自定义与重命名，并可选择使用启动器离线账户名称或社区 ID。
- **社区**：浏览、发帖、回复、附件与个人资料；登录后可将社区 ID 作为离线游戏名称。
- **敏感词检测**：离线名称保存和启动前会检查本地词库，支持从云端更新词库与云检测接口。
- **内容**：模组、资源包、光影、世界的启用/禁用、删除与更新检查；Modrinth 与 CurseForge（经 MCIM）下载。
- **整合包与数据包**：`.mrpack` / CurseForge / HMCL / MultiMC 导入与 `.mrpack` 导出；数据包按世界管理。
- **诊断**：`latest.log`、崩溃报告与 `hs_err` 分析，导出脱敏诊断包。
- **网络**：镜像源自动回退、断点续传、分段下载、内容寻址缓存。
- **更新提示**：启动时异步检查 GitHub Release，右下角提示新版本并跳转到发布页。
- **新手教程**：首次启动展示六步上手指引，包含用户名自定义与社区登录；可从主页菜单再次打开。
- **多语言**：简体中文、繁體中文、English、日本語。
- **Android 渲染器**：GL4ES。Krypton（NG-GL4ES）与 Vulkan（Zink + Turnip）暂时隐藏，待设备验证后恢复。

## 下载与安装

从 [Releases](https://github.com/crystelf/fograin-launcher/releases) 获取当前平台的安装包：

| 平台      | 产物     | 说明                                    |
|---------|--------|---------------------------------------|
| Windows | `.msi` | Windows 10 及以上                        |
| macOS   | `.dmg` | Apple 芯片（arm64）                       |
| Linux   | `.deb` | 需要 GTK 3 与 OpenGL                     |
| Android | `.apk` | Android 8.0（API 26）及以上，arm64 |

macOS 首次打开需要在
「系统设置 → 隐私与安全性」里允许，或执行
`xattr -dr com.apple.quarantine /Applications/Fograin.app`；

Windows SmartScreen 需要选择「仍要运行」。


## 已知限制

- 暂不支持微软正版登陆，待应用审核通过后将支持。
- 暂不提供皮肤与披风管理；第三方皮肤由服务端与 authlib-injector 在游戏内处理。
- 目标平台为 Windows / macOS / Linux 桌面与 Android；不提供 iOS 与 Web 版本。

## 离线名称与敏感词

离线名称可在账户面板中自定义和重命名，必须符合 Minecraft Java 版的 3–16 位字母、数字或下划线规则，并在保存和启动前经过敏感词检测。

设置中的「离线名称来源」可选择使用启动器离线账户名称或社区 ID。登录 Crystelf Lab 社区后，启动器会询问是否用社区 ID 替换当前离线名称。

### 本地词库

词库位于启动器数据目录：

- Windows：`%APPDATA%\Fograin`
- macOS：`~/Library/Application Support/Fograin`
- Linux：`~/.local/share/fograin`
- Android：应用私有目录

可用环境变量 `FOGRAIN_HOME` 覆盖数据目录。

- `sensitive_words.txt`：用户可编辑的本地词库，一行一个词；空行和以 `#` 开头的行会被忽略。匹配不区分大小写，按子串匹配。首次检查时会自动创建该文件并写入默认词条。
- `sensitive_words.json`：云端词库缓存，格式为：

```json
{
  "version": 1,
  "updatedAt": "2026-12-19T00:00:00Z",
  "words": ["word1", "word2"]
}
```

启动器每次检查都会合并 `sensitive_words.txt` 与 `sensitive_words.json`，因此云端更新不会删除本地 txt 中自行添加的词条。

### 敏感词 RPC 接口

以下 RPC 可通过 `CoreClient.rpc` 或 C ABI / JNI 的 JSON RPC 调用：

- `moderation.check`：本地检测。

```json
{"name": "PlayerName"}
```

返回：

```json
{"allowed": true, "matched": [], "files": ["sensitive_words.txt"], "wordCount": 6}
```

- `moderation.cloud.update`：从云端下载词库并写入 `sensitive_words.json`。

```json
{"url": "https://example.com/fograin/sensitive_words.json"}
```

云端 GET 该 URL 返回上面 `sensitive_words.json` 的 JSON 格式。RPC 返回 `version`、`count`、`updatedAt`、`source` 与 `file`。

- `moderation.cloud.check`：本地检测 + 云端检测。

```json
{"url": "https://example.com/fograin/check", "name": "PlayerName"}
```

云端 GET `url?name=<URL 编码后的名称>`，返回：

```json
{"allowed": false, "matched": ["word"]}
```

最终结果取本地与云端的交集：本地或云端任一拒绝，则 `allowed` 为 `false`。返回包含 `allowed`、`matched`、`files`、`wordCount`、`localAllowed` 与 `cloudAllowed`。

云接口当前不内置认证或签名，请按需要部署在自己的网关或服务之后。

## 从源码构建

需要 Rust 1.100、JDK 21 和（Android）Android SDK 37 / NDK 27。

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 桌面端
./scripts/build-jni-desktop.sh
./apps/compose/gradlew -p apps/compose :desktop:run

# Android：默认只构建 arm64-v8a（Apple 芯片模拟器直接运行 arm64 镜像）
./scripts/fetch-android-runtime-deps.sh --abi arm64-v8a
./scripts/build-android.sh --debug --abi arm64-v8a
./apps/compose/gradlew -p apps/compose :android:assembleDebug -Pfograin.abi=arm64-v8a

# Intel 主机上的 x86_64 模拟器：UI-only 轻量包，不含内置 JRE 与游戏 classpath
./scripts/build-android.sh --emulator
./apps/compose/gradlew -p apps/compose :android:assembleDebug \
  -Pfograin.abi=x86_64 -Pfograin.slim=true
```

测试：`./apps/compose/gradlew -p apps/compose :shared:desktopTest :desktop:test`。
打包：`./apps/compose/gradlew -p apps/compose :desktop:packageDistributionForCurrentOS`（只能打当前系统的包）。

## 许可

[GPL-3.0-only](LICENSE)。第三方依赖遵循各自的许可；分发时请一并保留其许可声明。
启动器的实现思路部分参考 PCL / PCL.Core（Apache-2.0）与 HMCL / HMCLCore
（GPL-3.0），本项目为独立实现，并保留上述项目的开源许可。

## 反馈

问题与建议请提交到 [Issues](https://github.com/crystelf/fograin-launcher/issues)，附上启动器日志或诊断包可以帮助定位。
