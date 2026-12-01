export const strings = (language: "zh-TW" | "en") => language === "en" ? en : zh;

const zh = {
	title: "Minecraft 版本切換器", loading: "載入中…", back: "返回軟體列表", snapshots: "顯示快照版本",
	installed: "目前安裝", minecraftVersion: "Minecraft 版本", projectVersion: "專案版本", build: "Build",
	outdated: "目前安裝的版本不是此軟體的最新 build。", unknown: "無法辨識目前的 server.jar。",
	experimental: "實驗性", deprecated: "已棄用", unsupported: "不再支援", versions: "個版本", builds: "個 builds",
	install: "安裝", installTitle: "安裝 Minecraft 版本", chooseBuild: "選擇 build", stable: "穩定", beta: "測試版",
	wipe: "安裝前清空伺服器檔案", wipeHelp: "這會永久刪除伺服器內所有可見檔案。",
	backup: "請先建立 Calagopus 備份。安裝只允許在伺服器完全離線時執行；插件不會自動停止或重新啟動伺服器。",
	confirmWipe: "再次確認清空", confirmWipeBody: "此操作無法復原。輸入 WIPE 才能繼續。", cancel: "取消",
	done: "版本安裝完成。", noTypes: "沒有可用的軟體類型。", noVersions: "沒有可用版本。",
	disabled: "管理員尚未為此伺服器 Egg 啟用版本切換器。",
	adminTitle: "Minecraft Version Changer 設定", enabledEggs: "啟用的 Minecraft Eggs", eggsHelp: "預設全部停用；只有選取的 Egg 可使用。",
	allowedTypes: "允許與排序的軟體類型", typesHelp: "留空代表全部；上下按鈕決定伺服器頁顯示順序。",
	language: "介面語言", apiUrl: "MCJars API 基底網址", apiKey: "MCJars API Key", keySaved: "已儲存加密金鑰",
	clearKey: "清除既有金鑰", save: "儲存設定", saved: "設定已儲存。", up: "上移", down: "下移",
};
const en: typeof zh = {
	title: "Minecraft Version Changer", loading: "Loading…", back: "Back to software", snapshots: "Show snapshot versions",
	installed: "Currently installed", minecraftVersion: "Minecraft version", projectVersion: "Project version", build: "Build",
	outdated: "The installed version is not the latest build for this software.", unknown: "The current server.jar could not be identified.",
	experimental: "Experimental", deprecated: "Deprecated", unsupported: "Unsupported", versions: "versions", builds: "builds",
	install: "Install", installTitle: "Install Minecraft version", chooseBuild: "Choose build", stable: "Stable", beta: "Beta",
	wipe: "Wipe server files before install", wipeHelp: "This permanently deletes every visible server file.",
	backup: "Create a Calagopus backup first. Installation only runs while the server is fully offline; the extension never stops or restarts it.",
	confirmWipe: "Confirm wipe again", confirmWipeBody: "This cannot be undone. Type WIPE to continue.", cancel: "Cancel",
	done: "Version installation completed.", noTypes: "No software types are available.", noVersions: "No versions are available.",
	disabled: "An administrator has not enabled Version Changer for this server Egg.",
	adminTitle: "Minecraft Version Changer settings", enabledEggs: "Enabled Minecraft Eggs", eggsHelp: "All Eggs are disabled by default; only selected Eggs can use this extension.",
	allowedTypes: "Allowed and ordered software types", typesHelp: "Leave empty for all types; the arrow buttons control server-page order.",
	language: "Interface language", apiUrl: "MCJars API base URL", apiKey: "MCJars API key", keySaved: "Encrypted key saved",
	clearKey: "Clear saved key", save: "Save settings", saved: "Settings saved.", up: "Move up", down: "Move down",
};

