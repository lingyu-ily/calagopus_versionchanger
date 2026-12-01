import { axiosInstance } from "@/api/axios.ts";
import {
	buildsSchema,
	eggsSchema,
	installedSchema,
	installResultSchema,
	settingsSchema,
	typesViewSchema,
	versionsSchema,
	type Settings,
} from "./schemas.ts";

const serverBase = (uuid: string) =>
	`/api/client/servers/${encodeURIComponent(uuid)}/extensions/ily.gfs.versionchanger`;
const adminBase = "/api/admin/extensions/ily.gfs.versionchanger";

export async function getTypes(uuid: string, signal?: AbortSignal) {
	const { data } = await axiosInstance.get(`${serverBase(uuid)}/types`, { signal });
	return typesViewSchema.parse(data);
}
export async function getInstalled(uuid: string, signal?: AbortSignal) {
	const { data } = await axiosInstance.get(`${serverBase(uuid)}/installed`, { signal });
	return installedSchema.parse(data);
}
export async function getVersions(uuid: string, kind: string, signal?: AbortSignal) {
	const { data } = await axiosInstance.get(`${serverBase(uuid)}/types/${encodeURIComponent(kind)}`, { signal });
	return versionsSchema.parse(data);
}
export async function getBuilds(uuid: string, kind: string, version: string, signal?: AbortSignal) {
	const { data } = await axiosInstance.get(
		`${serverBase(uuid)}/types/${encodeURIComponent(kind)}/${encodeURIComponent(version)}`,
		{ signal },
	);
	return buildsSchema.parse(data);
}
export async function install(uuid: string, build: number, delete_files: boolean) {
	const { data } = await axiosInstance.post(
		`${serverBase(uuid)}/install`,
		{ build, delete_files },
		{ timeout: 15 * 60 * 1000 },
	);
	return installResultSchema.parse(data);
}
export async function getSettings() {
	const { data } = await axiosInstance.get(`${adminBase}/settings`);
	return settingsSchema.parse(data);
}
export async function saveSettings(settings: Settings, api_key: string, clear_api_key: boolean) {
	const { api_key_configured: _, ...payload } = settingsSchema.parse(settings);
	const { data } = await axiosInstance.put(`${adminBase}/settings`, {
		...payload,
		api_key: api_key || null,
		clear_api_key,
	});
	return settingsSchema.parse(data);
}
export async function getEggs() {
	const items: ReturnType<typeof eggsSchema.parse>["items"] = [];
	for (let page = 1; page <= 100; page++) {
		const { data } = await axiosInstance.get(`${adminBase}/eggs`, { params: { page } });
		const result = eggsSchema.parse(data);
		items.push(...result.items);
		if (items.length >= result.total || result.items.length === 0) break;
	}
	return items;
}
export async function getAdminTypes() {
	const { data } = await axiosInstance.get(`${adminBase}/types`);
	return typesViewSchema.parse(data);
}

