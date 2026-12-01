# 歷史驗證紀錄 — 1.0.1

目前套件為 1.0.3，相容宣告為 `>=1.2.9, <1.3.0`，驗證目標為面板 1.2.9。以下是 1.0.1 的歷史紀錄，不能視為 1.0.3 的驗證結果；本次結果另存於原始碼目錄的 `VALIDATION-1.0.3.md`，並隨交付目錄提供 `驗證結果.md`。後續 1.2.x 尚未逐版驗證。

日期：2026-09-15。驗證目標為本機 Calagopus 1.2.1 原始碼 `C:\path\to\panel-release-1.2.1`。

## 自動驗證

| 檢查 | 結果 |
| --- | --- |
| Rust 單元測試 | `cargo test -p ily_gfs_versionchanger --no-fail-fast`：16 passed、0 failed；封裝測試預設 ignored |
| TypeScript | Calagopus 1.2.1 workspace 的 `tsc --noEmit`：通過 |
| 前端單元測試 | Node test runner：10 passed、0 failed |
| Vite production build | 通過；12,575 modules transformed、18 languages merged、約 5.66 秒 |
| 原生 ExtensionDistrFile | `parse_from_reader`、`validate`、panel version、backend/frontend extract：1 passed、0 failed |
| JPEG 原始檔雜湊與輸出 | 兩張圖片均輸出至 `frontend/dist`，大小與 SHA-256 逐位元相同 |

## 素材校驗

| 檔案 | Bytes | SHA-256 |
| --- | ---: | --- |
| `ily_gfs_versionchanger_icon.jpg` | 13,801 | `4CE9A4A029CE55C2B8CB732DF2D66C502CC65736DA4F47EFD7F058548783DDB4` |
| `ily_gfs_versionchanger_banner.jpg` | 114,488 | `F527D2EA1FF461EF94B8BA93BBE2F7CB58CD6090AE88652CB76B42D1488FE0A7` |

## 1.0.1 回歸修正

- 已在 `dash.gfscs.com` 的 `mc2` 版本頁重現 1.0.0 的 `build.kind`、`build.build_number`、`latest.kind` 與 `latest.build_number` 驗證錯誤。
- Rust 保持讀取 MCJars 的 `type`／camelCase，對 Calagopus API 固定輸出 `kind`／snake_case，並支援 cache 序列化 round-trip。
- 前端同時接受 1.0.0 camelCase 與 1.0.1 snake_case，正規化後維持既有內部型別。

## 測試邊界

- 測試不連線真實 Wings、不停止伺服器，也不刪除任何真實伺服器資料。
- Rust 測試涵蓋 MCJars camelCase schema、Calagopus snake_case 輸出與 cache round-trip、未知 manifest step、build 身分與路徑驗證、URL 帳密拒絕、Java image 精確配對、設定 allowlist、權限分離、快取秒數、離線門檻與部分失敗旗標。
- 前端測試涵蓋 1.0.0／1.0.1 build 回應相容、Egg 入口顯示／隱藏、執行中提示條件、server API 欄位擷取、類型排序、snapshot 篩選、單一 build 顯示與繁中／英文文字完整性。
- 實際 Wings 下載／解壓／刪除依產生的型別安全呼叫及離線重查實作；本機沒有啟動 Wings fixture，因此不宣稱已做端到端檔案操作。
- MCJars 可用性屬外部服務；本次只驗證 API client schema 與錯誤處理，不把網路服務狀態當成套件建置通過條件。
