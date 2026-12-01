import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { displayBuild, installedSchema, isSnapshot, shouldShowOfflineWarning, typesViewSchema, versionSchema } from "./schemas.ts";
import { strings } from "./messages.ts";

describe("Version Changer schemas", () => {
	it("keeps configured type order", () => {
		const value = typesViewSchema.parse({ language: "zh-TW", types: {
			PAPER: { name: "Paper", icon: "", homepage: "", description: "", experimental: false, deprecated: false, builds: 1, versions: { minecraft: 1, project: 0 } },
			VANILLA: { name: "Vanilla", icon: "", homepage: "", description: "", experimental: false, deprecated: false, builds: 1, versions: { minecraft: 1, project: 0 } },
		} });
		assert.deepEqual(Object.keys(value.types), ["PAPER", "VANILLA"]);
	});
	it("filters only explicit snapshot records", () => {
		assert.equal(isSnapshot(versionSchema.parse({ kind: "SNAPSHOT", builds: 1, latest: { id: 1, kind: "VANILLA", build_number: 1, experimental: false } })), true);
		assert.equal(isSnapshot(versionSchema.parse({ kind: "RELEASE", builds: 1, latest: { id: 2, kind: "VANILLA", build_number: 1, experimental: false } })), false);
	});
	it("uses project id for singleton builds", () => {
		assert.equal(displayBuild({ id: 1, kind: "FORGE", project_version_id: "47.3.0", build_number: 1, experimental: false }), "47.3.0");
	});
	it("normalizes the deployed 1.0.0 camelCase installed response", () => {
		const value = installedSchema.parse({
			build: { id: 12, type: "PAPER", versionId: "1.21.4", buildNumber: 42, experimental: false },
			latest: { id: 13, type: "PAPER", versionId: "1.21.4", buildNumber: 43, experimental: false },
		});
		assert.equal(value.build?.kind, "PAPER");
		assert.equal(value.build?.build_number, 42);
		assert.equal(value.latest?.build_number, 43);
	});
	it("keeps the corrected snake_case response canonical", () => {
		const value = installedSchema.parse({
			build: { id: 12, kind: "PAPER", version_id: "1.21.4", build_number: 42, experimental: false },
			latest: null,
		});
		assert.equal(value.build?.version_id, "1.21.4");
		assert.equal(value.build?.build_number, 42);
	});
	it("normalizes MCJars-style version summary fields", () => {
		const value = versionSchema.parse({
			type: "SNAPSHOT",
			builds: 1,
			latest: { id: 7, type: "VANILLA", versionId: "25w37a", buildNumber: 1, experimental: true },
		});
		assert.equal(value.kind, "SNAPSHOT");
		assert.equal(value.latest.kind, "VANILLA");
	});
	it("ships complete Traditional Chinese and English copy", () => {
		assert.equal(strings("zh-TW").install, "安裝");
		assert.equal(strings("en").install, "Install");
		assert.match(strings("zh-TW").backup, /備份/);
		assert.match(strings("en").backup, /backup/i);
	});
	it("shows the offline requirement only while the server is running", () => {
		assert.equal(shouldShowOfflineWarning("running"), true);
		assert.equal(shouldShowOfflineWarning("offline"), false);
		assert.equal(shouldShowOfflineWarning("starting"), false);
		assert.equal(shouldShowOfflineWarning("stopping"), false);
	});
});
