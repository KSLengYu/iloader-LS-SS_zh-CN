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

> **说明**：这是基于 [nab138/iloader](https://github.com/nab138/iloader)（官网：[iloader.app](https://iloader.app)）的自用修改版（非官方）。原版 `iloader` 本身就自带中文，这里主要只是顺手加了几个自己用的小改动。

<img width="2455" height="1542" alt="iloader-LS-SS_zh-CN 界面预览" src="./assets/preview.png" />

## 改了什么

- **加了两个中文版 SideStore 安装入口**：首页增加了 [SideStore-zh_CN](https://github.com/KSLengYu/SideStore-zh_CN) 和 [LiveContainer-SideStore-zh_CN](https://github.com/KSLengYu/LiveContainer-SideStore-zh_CN) 的安装按钮。
- **配对文件支持分开导出**：在「配对文件管理」里可以选择导出合并版 (`pairingFile.plist`)、单独的 RemotePairing (`PairingFile_RemoteRP.plist`) 或单独的 Lockdown (`PairingFile_Lockdown.plist`)。
- **减少 macOS 钥匙串弹窗**：因为自己编译的版本没有苹果开发者签名证书，原版每次读写都会弹系统钥匙串验证，所以改成了只在钥匙串存一把主密钥（服务名 `iloader-zh`），其余账号、Anisette 状态和证书在本地用 AES-256-GCM 加密保存。
- **同步上游更新**：配置了每天自动拉取上游新版本并重新打包发布到本仓库 Releases，应用内更新检查指向本仓库。

## 使用方法

- 确保系统已具备 `usbmuxd` 环境：
  - Windows：安装 [iTunes](https://apple.co/ms)（不要用 Microsoft Store 版）
  - macOS：系统自带
  - Linux：一般自带，没有的话通过包管理器安装 `usbmuxd`
- 从本仓库 [Releases](https://github.com/KSLengYu/iloader-LS-SS_zh-CN/releases) 下载对应平台安装包：
  - **macOS 版暂缺**：当前最新 Release（`v2.4.5` / `v2.4.3`）仅提供 Windows 与 Linux 安装包（自动发布工作流中的 `macos-latest` universal 构建因 runner 任务被取消，未产出 macOS 资产）。macOS 用户目前需从源码自行构建（`bun tauri build`），或使用旧版 `v2.4.2`。
  - **自行构建或使用 `v2.4.2` macOS 版时提示“已损坏”或无法打开**（未公证签名的原因）：把应用拖进「应用程序」后，在终端运行一次 `xattr -cr /Applications/iloader.app`
- 连接 iPhone / iPad 并信任电脑，打开应用登录 Apple ID 即可使用

## 原版基础功能

- 安装 SideStore / LiveContainer + SideStore、安装任意本地 `.ipa`
- 导入与管理配对文件（SideStore、StikDebug、Protokolle 等）
- 查看和吊销开发证书及 App ID

## 排查问题

- 应用内点击「查看日志」可看实时日志；需要更详细输出可在设置中将日志级别改为 `Debug`。
- 日志目录：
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
- [Ordyan777](https://github.com/Ordyan777): Eastern Armenian ( HYe ) & Western Armenian ( HYw )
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
- [bovae](https://github.com/bovae) & [b1twalker](https://github.com/b1twalker): Ukrainian (uk)
- [SabaZhvania](https://github.com/SabaZhvania): Georgian (ge)
- [Masterkey55](https://github.com/Masterkey55): European Portuguese (pt_pt) & Improved Brazilian Portuguese (pt_br)
- [tortilladepatatas123](https://github.com/tortilladepatatas123): Catalan (ca)
- [yozurukt](https://github.com/yozurukt): Improved Simplified Chinese (zh_cn), Traditional Chinese (zh_tw) & Cantonese (zh_hk)

## License

Copyright (C) 2026 nab138

The source code of this repository is licensed under the MIT License. See the [LICENSE](/LICENSE) file for the full text.

Branding, logos, media assets, and the name “iloader” are not licensed under the MIT License and are subject to separate restrictions.

You may retain or use branding materials in forks, tutorials, or documentation if you include a clear link to either the official site (https://iloader.app) or the iloader source code repository (https://github.com/nab138/iloader) and do not imply official endorsement. See [LICENSE-BRANDING](/LICENSE-BRANDING) for full details.

## Contributing

Please read our [Contributing](/CONTRIBUTING.md) policy before making a contribution.

## Future Plans

iloader is currently being overhauled, see the [trello board](https://trello.com/b/hAe1LHTj/iloader) for more info!
