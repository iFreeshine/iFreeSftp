# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | 繁體中文 | [Русский](README.ru.md) | [Español](README.es.md) | [日本語](README.ja.md) | [Deutsch](README.de.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Português (Brasil)](README.pt-BR.md)

桌面 SFTP 用戶端——Windows 與 Linux 雙平台，雙窗格、多標籤，快速、安全、完全免費。Rust + egui 原生實作，單一檔案、零隨附執行環境。

![Version](https://img.shields.io/badge/version-0.9.4-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

官網 <https://ifrees.top> · 發布頁 <https://github.com/iFreeshine/iFreeSftp/releases> · 取得註冊碼 <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **永久免費**：全部功能對所有使用者永久免費開放。贊助者勳章純屬自願贊助的榮譽標記，不解鎖、不限制任何功能。
>
> **授權**：以 [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html) 釋出。本儲存庫為**公開原始碼快照**——註冊/更新等私有模組程式碼刻意不納入。由此原始碼建置可直接編譯執行（無啟用入口，見下方「建置」）。快照僅供展示與分支開發，**不保證與發布版完全一致**。

---

## 螢幕截圖

| | |
|---|---|
| ![雙窗格、深色主題](docs/screenshots/1.png) | ![雙窗格、淺色主題](docs/screenshots/2.png) |
| ![工作階段匯入](docs/screenshots/3.png) | ![校驗碼](docs/screenshots/4.png) |

## 為什麼選 iFreeSftp

- **多資料夾傳輸快如閃電**——超過門檻的目錄會在伺服器端打包成單一 tar 串流、抵達後解包：上萬檔案的目錄一趟往返送完，不再逐檔往來；上傳、下載、同主機遠端→遠端一體適用，並自動回退逐檔模式、支援位元組斷點續傳，可選傳輸後校驗（SHA-256/512/SM3，本機與伺服器兩端計算）及早發現損毀
- **逐檔衝突決策**——覆蓋對話框是一份核取清單：要覆蓋的檔案打勾、不要的留空，支援整批全選；目標比來源新的項目預設不打勾，一個檔案變動不會逼你全有全無
- **雙窗格、IDE 式多標籤**——兩側資料夾視窗各自承載獨立標籤（本機或遠端），多主機並行不必切視窗
- **內建 MCP 伺服器**——把 AI 助手接上你的伺服器：Claude Desktop、Cursor 等 MCP 用戶端可經既有主機瀏覽遠端目錄、收發檔案，內建路徑白名單、兩段式刪除確認與完整稽核日誌（見 [docs/mcp.md](docs/mcp.md)，英文）
- **一鍵匯入主機**——從 WinSCP、FileZilla、PuTTY 或 OpenSSH 設定檔轉換而來？主機名單直接帶走：先徵詢同意再本機掃描、預覽判重、勾選匯入；只搬連線資訊，密碼一律不讀取
- **預設安全**——首次連線確認主機指紋（SHA256）之後記住；伺服器金鑰變更直接拒絕連線，杜絕中間人攻擊；密碼加密存放；所有遠端下發的連結（公告、更新、贊助）開啟前都經過嚴格的 http(s) 啟動器守衛
- **內建編輯器與遠端編輯回存**——下載暫存副本、編輯、儲存、自動回傳上傳；檔案 mtime 衝突偵測會在檔案被他人改動時提醒你
- **真正的檔案總管手感**——拖放傳輸、橡皮筋框選、同步瀏覽檔案比對、傳輸佇列逐檔進度與重試
- **伺服器工具隨手可用**——chmod 九宮格即時拉取、伺服器端校驗碼、主機命令視窗完整工作階段日誌；目錄刪除優先伺服器端 `rm -rf`（回退 SFTP 遞迴）快速完成
- **週到的連線處理**——連線/操作逾時、延遲重試、keep-alive；錯誤呈現在狀態列與日誌面板，不會無止盡卡住
- **單一檔案、免安裝**——一個可攜檔案、零執行環境：Windows exe 的匯入表只有系統 DLL，或 Linux tar.gz；深淺主題、多語言介面執行時即時切換

## 與同類軟體比較

iFreeSftp 與 Windows 主流 SFTP 用戶端的比較（整理自各廠商公開文件，2026 年 10 月——如有錯誤歡迎以 issue 指正）：

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| 授權 | AGPL-3.0，免費 | GPL，免費 | GPL，免費 | 免費增值（Home 限縮、Pro 付費） |
| 雙窗格、**兩側**皆可獨立多標籤 | ✓ | 僅工作階段標籤、窗格固定 | 窗格固定、無標籤 | 終端標籤＋側邊 SFTP 瀏覽器 |
| 伺服器端直達遠端→遠端 | △ 規劃中——同主機複製目前經本機以單一打包串流（tar）中轉 | 經你的電腦逐檔重傳 | ✗ 不支援 | ✗ 不支援 |
| 遠端編輯自動回傳上傳 | ✓ | ✓ | △ 儲存時詢問 | △ 經 SFTP 瀏覽器 |
| 兩資料夾同步瀏覽比對 | ✓ | ✓（synchronize） | ✗ | ✗ |
| 伺服器端校驗碼（SHA-256/512、SM3） | ✓（SM3 僅經伺服器端 openssl） | ✓ | ✗ | ✗ |
| 可攜單一執行檔、免安裝 | ✓ | ✓ | △ | ✓ |
| 內建 MCP 伺服器（AI 整合） | ✓ | ✗ 無內建 | ✗ | ✗ |

## 下載

從 [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) 或 [ifrees.top](https://ifrees.top) 取得最新的 `iFreeSftp-vX.Y.Z-win-x64.zip`：

```
ifreeSftp.exe           # 單一 exe——就這樣（無執行環境、無需附帶 DLL）
```

解壓縮到任意位置後執行 `ifreeSftp.exe`。或從原始碼建置（見下）。

> 請只從上述連結下載；第三方重新打包的複製品無完整性保證。

## 螢幕截圖

<!-- TODO: Rust UI 截圖待補——見 MIGRATION.md §7。勿沿用 C#/WinUI 3 截圖。 -->

## 從原始碼建置

需求：Windows 與 [Rust](https://rustup.rs)（工具鏈由 `rust-toolchain.toml` 釘選）。

```powershell
.\build.ps1 build      # Debug 建置（開箱即編譯）
.\build.ps1 test       # cargo test
.\build.ps1 run        # 建置並執行
.\build.ps1 release    # Release 原始碼驗證建置 -> release\ifreeSftp-<ver>-win64.exe（先執行版本檢查；非發布產物——發布建置來自私有儲存庫）
.\build.ps1 clean      # 清理
```

注意：離線註冊碼驗證需要私有閉源模組，**本儲存庫不含**；由此原始碼編譯的版本沒有啟用入口。**發布版應用程式（Windows 64 位元、Microsoft Store、Linux）由私有開發儲存庫建置，一律含註冊**——本展示快照不保證與其一致。

## 儲存庫結構

```
ifreeSftp/                     # Rust 工作區（src/ + build.rs + Cargo.toml + 工具鏈釘選）
tools/
└── check-version.ps1          # 版本一致性關卡（Cargo.toml <-> README 徽章 <-> CHANGELOG）
.github/workflows/build.yml    # CI：push/PR 時原始碼建置 + 測試
docs/screenshots/              # 截圖
build.ps1                      # 建置指令碼
MIGRATION.md                   # 本儲存庫的更新與發布規則（修改前必讀）
```

## 功能

| 模組 | 重點 |
|---|---|
| 主視窗 | **雙窗格＋多標籤**：兩側各自承載獨立標籤（IDE 張標籤列）；逐標籤本機瀏覽或遠端連線；傳輸佇列、主機命令/日誌面板 |
| 連線 | russh（ring 後端）連線，密碼或私鑰認證（OpenSSH/PEM）、keep-alive |
| 主機管理 | 主機卡片：新增/編輯/複製/刪除、點擊連線、活動中高亮 |
| 工作階段匯入 | 一鍵匯入 WinSCP（INI/登錄檔）、FileZilla 站台管理員、PuTTY、OpenSSH `~/.ssh/config` 與 iFreeSftp 自家存檔；先徵詢同意的精靈、預覽判重；密碼與登入後命令一律不匯入——只搬連線資訊 |
| 連線安全 | 首次連線主機指紋（SHA256）確認、之後記住；伺服器金鑰變更直接拒絕（防中間人） |
| 逾時與重試 | 連線逾時、逐操作逾時（錯誤呈現於狀態列與日誌面板）、重試上限、重試延遲、keep-alive 間隔 |
| 傳輸 | 拖放與右鍵選單傳輸；目錄傳輸檔案數達門檻自動打包為單一 tar 串流（逐檔回退）；斷點續傳；傳輸佇列含等待/失敗頁籤與整批重跑；目錄迴圈與 128 層深度防護 |
| 傳輸後校驗 | 可選雙端雜湊（SHA-256/512/SM3）：本機必算，伺服器端經 exec 通道有餘力時下命令；不一致檔案標記失敗；任一端無法產生雜湊時跳過該檔（見能力矩陣） |
| 設定 | 分類（外觀/連線/編輯器/傳輸/註冊）、即時生效、以 JSON 持久化於 `%LOCALAPPDATA%\iFreeSftp\` |
| 贊助者勳章 | 發布版輸入 ifrees.top 註冊碼（離線 ECDsa P-256 驗證）、金色「Supporter」勳章、遠端公告（由此儲存庫原始碼編譯的版本不含啟用）；註冊不影響任何功能 |
|在地化 | 繁體中文/简体中文/English/日本語/Русский/Español 執行時切換，並支援 exe 同目錄 `locales\*.toml` 外置社群語言包；全部介面字串多語化 |
| 主題 | 深色 / 淺色 |
| 檔案編輯 | 內建編輯器：依內容嗅探的「編輯」選單（前 8 KB 探測、非副檔名清單）、行號、尋找、復原；支援外部編輯器 |
| 遠端編輯 | 下載暫存副本＋儲存自動回傳上傳；mtime 衝突偵測與確認對話框；逐主機暫存清理 |
| 右鍵選單 | 完整本機選單（傳至另一側、編輯、重新命名、刪除、新增資料夾/檔案、重新整理）；遠端選單另含 chmod 九宮格即時拉取與 SHA-256/SHA-512/SM3 校驗碼 |
| 檔案比對 | 同步瀏覽啟用後；兩側清單按名稱對齊，高亮單側存在（注意）與大小/mtime 不同（嚴重）列 |
| 橡皮筋框選 | 兩側清單皆可拖曳框選多筆，Ctrl 加選 |
| MCP 伺服器 | 發布版內建 MCP（Model Context Protocol）伺服器：18 個工具涵蓋工作階段、瀏覽、傳輸與刪除；路徑白名單（`allow_roots`）、速率限制、兩段式刪除確認令牌、稽核日誌——見 [docs/mcp.md](docs/mcp.md)（英文） |

## 架構

桌面應用程式、無伺服器後端；單一工作區 crate：

- **UI**：egui 0.37 / eframe——`src/ui/`（窗格、對話框、主機面板、設定、編輯器視窗、匯入精靈）
- **SSH/SFTP**：russh 0.65（ring 後端）＋ russh-sftp 3.0；專職工作者執行緒跑 current-thread tokio 執行環境，UI 執行緒以通道交換命令/事件、絕不阻塞繪製幀
- **傳輸**：佇列工作者含 tar 加速目錄模式、斷點續傳、傳輸後校驗、顯式堆疊目錄走訪含迴圈/深度防護
- **註冊**：ECDsa P-256 離線驗證位於閉源模組、不屬於本儲存庫（見上方能力說明）
- **執行環境**：Rust `x86_64-pc-windows-gnu`、自包含 CRT 連結——匯入表只含 Windows 系統 DLL

## 能力矩陣（對外措辭）

行為與 C# 版或直覺預期不同之處，以下表為準：

| 能力 | 狀態 | 說明 |
|---|---|---|
| 逐檔 mtime 保留 | **支援** | 上傳設定遠端 mtime（SFTP SETSTAT）；下載還原本機 mtime；tar 傳輸原生攜帶 mtime；傳輸設定可切換（「傳輸後保留修改時間」） |
| tar 傳輸的 mtime 保留 | 支援 | tar 封存原生攜帶 mtime/權限，雙向皆然 |
| 傳輸衝突決策 | 逐項 | 覆蓋對話框為逐檔核取清單——打勾覆蓋、留空跳過、整批全選；目標較新的項目預設不打勾；取消則捨棄整批待傳 |
| 傳輸後校驗結構 | 雙端 | 本機端必算（M-11，含 SM3）；伺服器端視 exec 通道而定——任一端無法產生雜湊即跳過該檔校驗 |
| SM3 | **本機支援** | 內建串流實作 GB/T 32905-2016（`src/sm3.rs`、零新依賴、釘選標準附錄 A 測試向量）；伺服器端 SM3 在有 openssl 時經 `openssl dgst -sm3` 達成 |
| Windows 伺服器端雜湊 | 不支援 | 非 POSIX shell；校驗碼選單停用 |
| `.ppk` 私鑰 | 不支援 | russh 只讀 OpenSSH/PEM 金鑰 |
| hosts.json 損毀 | 帶時間戳備份 | 無法讀取的存檔原樣複製為 `hosts.json.corrupt-{timestamp}.bak`，主機面板紅色提示指出資料去向，可解析的剩餘部分照常載入 |

## 註冊 / 贊助者勳章

設定 → 註冊（發布版）：離線驗證的註冊碼、金色「Supporter」勳章、遠端公告。**註冊不改變任何功能**——勳章純屬榮譽。驗證全程離線（ECDsa P-256）。由此儲存庫編譯的版本沒有啟用入口。

## 贊助

如果 iFreeSftp 幫你省了時間，一筆小額贊助能讓開發持續——並附贈應用程式內的金色 **Supporter** 勳章：

- 國際：[Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115)——直接選購註冊碼
- 中國大陸：[愛發電 · 註冊碼項目](https://afdian.com/item/3a69f926c4ac11f1878052540025c377)（微信/支付寶；完整詳情可能需要登入）

贊助後，在 Ko-fi Commissions 或愛發電開一張請求、附上你想要的勳章署名；作者會回寄簽章的註冊碼（見設定 → 註冊）。

## 授權

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)
