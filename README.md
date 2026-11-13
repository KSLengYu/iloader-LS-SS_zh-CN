<a href="https://iloader.app">
  <picture align="left" >
    <source media="(prefers-color-scheme: dark)" srcset="/iloader.svg">
    <img align="left" width="90" height="90" src="/iloader-dark.svg">
  </picture>
  
  <div id="user-content-toc">
    <ul style="list-style: none;">
      <summary>
        <h1>iloader</h1>
      </summary>
    </ul>
  </div>
</a>

---

[![Build iloader](https://img.shields.io/github/actions/workflow/status/KSLengYu/iloader-LS-SS_zh-CN/build.yml?style=flat&logo=github&logoColor=white&label=Build%20iloader)](https://github.com/KSLengYu/iloader-LS-SS_zh-CN/actions/workflows/build.yml)
[![Upstream](https://img.shields.io/badge/Upstream-nab138%2Filoader-blue?style=flat&logo=github)](https://github.com/nab138/iloader)

> **非官方修改版说明 / Unofficial Fork Notice**：本仓库是基于上游开源项目 [nab138/iloader](https://github.com/nab138/iloader)（官网：[iloader.app](https://iloader.app)）的**非官方中文增强分支**，与原项目及作者无官方关联。如需原版请前往 [iloader.app](https://iloader.app) 或 [nab138/iloader](https://github.com/nab138/iloader)。

轻松安装中文版 SideStore / LiveContainer + SideStore 并一键导入与管理配对文件。

<img width="2455" height="1542" alt="iloader-LS-SS_zh-CN 界面预览" src="./assets/preview.png" />

## 本分支新增特性（对比上游原版）

- **内置中文版一键安装**：直接集成 [SideStore-zh_CN](https://github.com/KSLengYu/SideStore-zh_CN) 与 [LiveContainer-SideStore-zh_CN](https://github.com/KSLengYu/LiveContainer-SideStore-zh_CN) 的 `nightly` 安装入口，自动导入证书与配对文件。
- **配对文件分级导出**：在「配对文件管理」页面支持按需选择导出 **合并版 (`pairingFile.plist`)**、**仅 RemotePairing (`PairingFile_RemoteRP.plist`)** 或 **仅 Lockdown (`PairingFile_Lockdown.plist`)**。
- **单主密钥 + 本地 AES-256-GCM 加密库**：仅在系统钥匙串中保存 1 把主密钥（独立服务名 `iloader-zh`）并在内存缓存，Apple ID 凭据、Anisette 状态、证书与配对数据全部在本地以 AES-256-GCM 加密存储，大幅减少 macOS 反复弹窗询问钥匙串密码的次数，同时不降低本地安全隔离级别。
- **上游自动同步与独立自动更新**：每天自动同步上游 [nab138/iloader](https://github.com/nab138/iloader) 新版本并构建本分支签名更新包，内置更新器指向本仓库 Releases。

## 使用方法

- 确保系统已具备 `usbmuxd` 环境：
  - Windows：安装 [iTunes](https://apple.co/ms)（勿使用 Microsoft Store 版本缺失组件的环境）
  - macOS：系统内置
  - Linux：通常随系统提供，如未安装请通过包管理器安装 `usbmuxd`
- 从本仓库的 [Releases](https://github.com/KSLengYu/iloader-LS-SS_zh-CN/releases) 下载对应平台的最新版本
  - **macOS 提示“已损坏”或无法打开时**（因非 Apple 公证签名构建）：将应用拖入“应用程序”后在终端执行 `xattr -cr /Applications/iloader.app`
- 将 iOS 设备通过数据线连接到电脑并信任此电脑
- 打开应用并登录 Apple ID
- 选择需要执行的操作（如安装 `SideStore (zh_CN)` 或 `LiveContainer + SideStore (zh_CN)`）

## 基础功能

- 一键安装 SideStore（或 LiveContainer + SideStore），自动导入开发证书并放置 RemotePairing + Lockdown 配对文件
- 安装任意本地 `.ipa` 文件
- 常见错误的中文排查提示
- 管理设备配对文件（适用于 StikDebug、SideStore、Protokolle 等工具）
- 查看与吊销开发证书及 App ID

## 故障排查

- 遇到上游基础功能问题可参考 [nab138/iloader](https://github.com/nab138/iloader/issues) 或 [idevice Discord](https://discord.gg/EA6yVgydBz)；本分支专属功能问题欢迎在本仓库提交 Issue。
- 可通过应用内的「查看日志」排查问题；若无输出，请在设置中将日志级别调整为 `Debug`。
- 完整日志文件位置：
  - Windows: `%APPDATA%\me.nabdev.iloader\logs`
  - macOS: `~/Library/Application Support/me.nabdev.iloader/logs`
  - Linux: `~/.local/share/me.nabdev.iloader/logs/`

## Translating

iloader needs localization! If you speak another language and notice iloader does not support it or has mistakes, please consider contributing.

To update/edit an existing language, make a PR modifying `src/locales/<lang>.json`.

To add a new language, add your language to `src/i18next.ts`, and in `src/locales` copy `en.json` to a new file titled `<langcode>.json` and update the strings.

**i18next.ts:**

```ts
const languages = [
  ["en", "English"],
  ["es", "Español"],
  // Your language here...
] as const;
```

You can also add your name to the translators section of the README.

Thank you for translating!

## Building from source

1. Install [bun](https://bun.sh) (or [Node.js](https://nodejs.org)) and [Rust](https://www.rust-lang.org/tools/install)
2. Clone the repository and `cd` into it
3. Run `bun i` (or `npm i`)

For development with hot reload: `bun tauri dev` (or `npm run tauri dev`)
Make a production build: `bun tauri build` (or `npm run tauri build`)

## Credits

- Icon made by [Transistor](https://github.com/transistor-exe)
- UI improved by [StephenDev0](https://github.com/StephenDev0)
- [idevice](https://github.com/jkcoxson/idevice) by [jkcoxson](https://github.com/jkcoxson) for communicating with iOS devices
- [isideload](https://github.com/nab138/isideload) for installing apps
  - [idevice](https://github.com/jkcoxson/idevice) by [jkcoxson](https://github.com/jkcoxson) crate is used to communicate with the device
  - [apple-codesign-quick](https://github.com/Dadoum/apple-codesign-quick) by [Dadoum](https://github.com/Dadoum) for codesigning and entitlements
  - [Impactor](https://github.com/claration/Impactor) by [claration](https://github.com/claration) was used as a reference for cryptography operations (converting certs to p12, etc.).
  - [Sideloader](https://github.com/Dadoum/Sideloader) by [Dadoum](https://github.com/Dadoum) was used as a reference for how apple private developer endpoints work
- [idevice_pair](https://github.com/jkcoxson/idevice_pair) was used as a reference for pairing file management
- App made with [tauri](https://tauri.app)

## Translators

Thank you to everyone who has contributed translations! See the [Translating](#translating) section if you would like to contribute as well.

- [By3lish](https://github.com/by3lish): Azerbaijani (az)
- [TNT-333](https://github.com/TNT-333): German (de)
- [basketshoe](https://github.com/basketshoe): Italian (it)
- [baocreata](https://github.com/baocreata): Vietnamese (vt)
- [IamArayel](https://github.com/IamArayel): French (fr)
- [kkula9999](https://github.com/kkula9999): Traditional & Simplified Chinese (zh_tw & zh_cn)
- [sibwaze](https://github.com/sibwaze): Russian (ru)
- [notmalicik](https://github.com/notmalicik): Română (ro)
- [mirdukkkkk](https://github.com/mirdukkkkk): Improved Russian (ru)
- [okinaau](https://github.com/okinaau): Arabic (ar)
- [ChouChiu](https://github.com/ChouChiu): Cantonese (zh_hk) & Improved Chinese (zh_tw & zh_cn)
- [marcinmajsc](https://github.com/marcinmajsc): Polish (pl)
- [ern775](https://github.com/ern775): Turkish (tr)
- [canpng](https://github.com/canpng): Improved Turkish (tr)
- [jazoppix](https://github.com/jazoppix): Spanish (es)
- [eseiker](https://github.com/eseiker): Korean (ko)
- [seomin0610](https://github.com/seomin0610): Improved Korean (ko)
- [Ordyan777](https://github.com/Ordyan777): Armenian (am)
- [kakik0u](https://github.com/kakik0u): Japanese (ja)
- [lkspodmol](https://github.com/lkspodmol): Czech (cs_cz)
- [marcusherelammonstyle-cmd](https://github.com/marcusherelammonstyle-cmd): Swedish (sv)
- [MCI49312](https://github.com/MCI49312): Hungarian (hu)
- [Kynonim](https://github.com/Kynonim): Indonesian (id)
- [DD00031](https://github.com/DD00031): Dutch (nl)
- [Toritan123](https://github.com/Toritan123): Improved Japanese (ja)
- [marcinmajsc](https://github.com/marcinmajsc): Improved Polish (pl)
- [dleiferives](https://github.com/dleiferives): Greek (el)
- [ShadowWLX](https://github.com/ShadowWLX): Improved French (fr)
- [fkpcomposer](https://github.com/fkpcomposer): Brazilian Portuguese (pt_br)
- [474FrediFred](https://github.com/474FrediFred): Swiss German (de_ch)
- [bovae](https://github.com/bovae) & [b1twalker](https://github.com/b1twalker): Ukranian (uk)
- [SabaZhvania](https://github.com/SabaZhvania): Georgian (ge)

## License

Copyright (C) 2026 nab138

The source code of this repository is licensed under the MIT License. See the [LICENSE](/LICENSE) file for the full text.

Branding, logos, media assets, and the name “iloader” are not licensed under the MIT License and are subject to separate restrictions.

You may retain or use branding materials in forks, tutorials, or documentation if you include a clear link to either the official site (https://iloader.app) or the iloader source code repository (https://github.com/nab138/iloader) and do not imply official endorsement. See [LICENSE-BRANDING](/LICENSE-BRANDING) for full details.

## Contributing

Please read our [Contributing](/CONTRIBUTING.md) policy before making a contribution.

## Future Plans

iloader is currently being overhauled, see the [trello board](https://trello.com/b/hAe1LHTj/iloader) for more info!
