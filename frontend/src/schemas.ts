import { z } from "zod";

function normalizeBuild(value: unknown) {
	if (!value || typeof value !== "object" || Array.isArray(value)) return value;
	const input = value as Record<string, unknown>;
	return {
		...input,
		kind: input.kind ?? input.type,
		project_version_id: input.project_version_id ?? input.projectVersionId,
		version_id: input.version_id ?? input.versionId,
		build_number: input.build_number ?? input.buildNumber,
	};
}

function normalizeVersion(value: unknown) {
	if (!value || typeof value !== "object" || Array.isArray(value)) return value;
	const input = value as Record<string, unknown>;
	return { ...input, kind: input.kind ?? input.type };
}

export const buildSchema = z.preprocess(normalizeBuild, z.object({
	id: z.number().int().positive(),
	kind: z.string(),
	project_version_id: z.string().nullable().optional(),
	version_id: z.string().nullable().optional(),
	build_number: z.number().int().nonnegative(),
	experimental: z.boolean(),
	created: z.string().nullable().optional(),
}));
export const typeSchema = z.object({
	name: z.string(),
	icon: z.string(),
	homepage: z.string(),
	description: z.string(),
	experimental: z.boolean(),
	deprecated: z.boolean(),
	builds: z.number().int().nonnegative(),
	versions: z.object({ minecraft: z.number(), project: z.number() }),
});
export const versionSchema = z.preprocess(normalizeVersion, z.object({
	kind: z.string().nullable().optional(),
	supported: z.boolean().nullable().optional(),
	java: z.number().int().nullable().optional(),
	builds: z.number().int().nonnegative(),
	latest: buildSchema,
}));
export const typesViewSchema = z.object({
	language: z.enum(["zh-TW", "en"]),
	types: z.record(z.string(), typeSchema),
});
export const versionsSchema = z.object({ success: z.boolean(), builds: z.record(z.string(), versionSchema) });
export const buildsSchema = z.object({ success: z.boolean(), builds: z.array(buildSchema) });
export const installedSchema = z.object({ build: buildSchema.nullable(), latest: buildSchema.nullable() });
export const installResultSchema = z.object({
	build: buildSchema,
	jarfile_updated: z.boolean(),
	image_updated: z.boolean(),
	image: z.string().nullable(),
	warnings: z.array(z.string()),
});
export const settingsSchema = z.object({
	enabled_egg_uuids: z.array(z.string()),
	allowed_types: z.array(z.string()),
	language: z.enum(["zh-TW", "en"]),
	api_base_url: z.url(),
	api_key_configured: z.boolean(),
});
export const eggsSchema = z.object({
	items: z.array(z.object({ uuid: z.string(), label: z.string() })),
	total: z.number(),
	page: z.number(),
});

export type Build = z.infer<typeof buildSchema>;
export type SoftwareType = z.infer<typeof typeSchema>;
export type Version = z.infer<typeof versionSchema>;
export type Installed = z.infer<typeof installedSchema>;
export type Settings = z.infer<typeof settingsSchema>;
export type Egg = z.infer<typeof eggsSchema>["items"][number];

export function isSnapshot(version: Version): boolean {
	return version.kind?.toUpperCase() === "SNAPSHOT";
}

export function displayBuild(build: Build): string {
	return build.build_number === 1 && build.project_version_id
		? build.project_version_id
		: String(build.build_number);
}

export function shouldShowOfflineWarning(state: "offline" | "starting" | "stopping" | "running"): boolean {
	return state === "running";
}
