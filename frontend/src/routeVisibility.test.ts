import assert from "node:assert/strict";
import { afterEach, describe, it } from "node:test";
import {
	captureServerAvailability,
	clearServerAvailabilityForTests,
	setServerAvailability,
	showForServerPath,
} from "./routeVisibility.ts";

describe("Version Changer route visibility", () => {
	afterEach(clearServerAvailabilityForTests);

	it("shows the route only for an explicitly enabled server", () => {
		setServerAvailability("enabled", true);
		setServerAvailability("disabled", false);
		assert.equal(showForServerPath("/server/enabled/minecraft/versions"), true);
		assert.equal(showForServerPath("/server/disabled"), false);
		assert.equal(showForServerPath("/server/unknown"), false);
	});

	it("captures the extension field only from the server detail response", () => {
		captureServerAvailability("/api/client/servers/demo", {
			server: { version_changer_enabled: true },
		});
		captureServerAvailability("/api/client/servers/other/extensions/x", {
			server: { version_changer_enabled: true },
		});
		assert.equal(showForServerPath("/server/demo"), true);
		assert.equal(showForServerPath("/server/other"), false);
	});
});
