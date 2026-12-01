# Calagopus Minecraft Version Changer 1.0.3

相容宣告為 `panel_version = ">=1.2.9, <1.3.0"` 的原生 Rust/Axum + React/Mantine 擴充套件。驗證目標為 Calagopus 1.2.9；後續 1.2.x 可通過版本檢查，但尚未逐版驗證，面板 API 變更時仍可能需要更新外掛。舊面板請使用原先對應版本的安裝包。它使用 MCJars 取得軟體類型、Minecraft 版本、build、反向雜湊資料與 installation manifest，並透過 Wings 在伺服器離線時安裝所選版本。

## 1.0.3 修正

- 更新面板相容範圍及 Rust／前端套件版本。
- 延續外掛識別碼、API、權限與既有設定，不新增資料庫遷移。
- 1.2.9 測試結果與尚未執行的實機驗收項目見 `VALIDATION-1.0.3.md`。

## 1.0.2 修正

- 兩處 `batch_sync` 改為傳入完整 `State`，符合面板 1.2.7 的同步介面。
- HTTP User-Agent 版本自動取自 Rust 套件版本，避免升版後仍回報舊版。
- 外掛識別碼、既有設定與資料庫格式不變，沒有新增遷移。

## 1.0.1 修正

- 修正 MCJars camelCase build 資料被直接輸出至 Calagopus API，造成前端找不到 `kind` 與 `build_number` 的問題。
- API 現在固定輸出 snake_case；前端仍相容 1.0.0 的 camelCase 回應，以涵蓋更新期間的快取或前後端短暫版本差異。
- 伺服器版本頁不再顯示 banner；備份／離線提示只在 power state 為 `running` 時顯示。

## 安全行為

- 所有 Eggs 預設停用，必須由管理員明確加入 allowlist。
- 安裝只在 Wings 回報 `offline` 時執行；不會自動 stop、kill 或重新啟動。
- 每台伺服器同時只允許一個安裝工作，進行中或在線時回傳 HTTP 409。
- 一般安裝會移除 `libraries` 後依 manifest 執行 download、unzip、remove。
- 清空安裝另需 `version-changer.wipe` 權限、UI 二次確認，而且不允許帳號有隱藏路徑時執行。
- manifest 的 build ID、URL scheme 與所有相對路徑都在操作 Wings 前驗證；部分失敗會回傳 `may_be_partial: true` 與 `failed_step`。
- 安裝後嘗試設定 `SERVER_JARFILE=server.jar`，並選擇 Egg 中第一個符合 MCJars Java 版本的 Docker image；無法更新時以 warning 回報。

## 權限

- `version-changer.view`：檢視版本與目前版本。
- `version-changer.install`：離線安裝版本。
- `version-changer.wipe`：安裝前清空檔案。

## 管理設定

後台 Extensions 卡片可設定 Egg allowlist、軟體類型限制與順序、繁中／英文、MCJars API base URL，以及新增／保留／清除加密 API key。API 不會回傳金鑰明文。`allowed_types` 留空代表允許 MCJars 公開回傳的全部類型。

## API

管理前綴：`/api/admin/extensions/ily.gfs.versionchanger`

- `GET/PUT /settings`
- `GET /eggs`
- `GET /types`

伺服器前綴：`/api/client/servers/{server}/extensions/ily.gfs.versionchanger`

- `GET /installed`
- `GET /types`
- `GET /types/{type}`
- `GET /types/{type}/{version}`
- `POST /install`，body：`{ "build": 123, "delete_files": false }`

類型快取 300 秒；版本與 build 快取 120 秒。預設 MCJars URL 為 `https://versions.mcjars.app`。

## 素材

`frontend/public/ily_gfs_versionchanger_icon.jpg`（256×256）與 `ily_gfs_versionchanger_banner.jpg`（1920×1080）由使用者指定，原封不動取自本機 Pterodactyl 來源外掛；檔名加入套件前綴以避免衝突。程式碼為 Calagopus 原生重寫，不包含來源外掛的商店、價格、破解宣告或外部 CDN。

## 建置與封裝

開發模式需把原始碼目錄接入 `backend-extensions/ily_gfs_versionchanger`，並把其中的 `frontend` 目錄接入 `frontend/extensions/ily_gfs_versionchanger`。之後：

```powershell
$env:SQLX_OFFLINE = 'true'
cargo test -p ily_gfs_versionchanger
cd frontend
pnpm exec tsc -p ../backend-extensions/ily_gfs_versionchanger/frontend/tsconfig.json
pnpm vite build
```

封裝：

```powershell
./scripts/package.ps1 -Output './ily_gfs_versionchanger-1.0.3.c7s.zip'
```

最終檔名為 `ily_gfs_versionchanger-1.0.3.c7s.zip`。Docker heavy 將舊包移至掃描目錄外備份，將新包以 `ily_gfs_versionchanger.c7s.zip` 放入 `/app/extensions` 對應的主機目錄，再重啟面板服務；同一外掛只能有一份 ZIP。完整步驟見 `C:/path/to/Plugins/panel-1.2.9-extension-fixes/更新步驟.md`。

原始碼安裝更新已安裝外掛時，先執行 `panel-rs extensions update ./ily_gfs_versionchanger-1.0.3.c7s.zip`，再執行 `panel-rs extensions apply`。
