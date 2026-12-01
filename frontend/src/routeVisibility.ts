const enabledServers = new Map<string, boolean>();

export function setServerAvailability(server: string, enabled: boolean) {
	enabledServers.set(server, enabled);
}

export function captureServerAvailability(url: string | undefined, data: unknown) {
	const match = url?.match(/^\/api\/client\/servers\/([^/?]+)\/?(?:\?.*)?$/);
	if (!match || !data || typeof data !== "object" || !("server" in data)) return;
	const server = (data as { server?: unknown }).server;
	if (!server || typeof server !== "object" || !("version_changer_enabled" in server)) return;
	const enabled = (server as { version_changer_enabled?: unknown }).version_changer_enabled;
	if (typeof enabled === "boolean") setServerAvailability(decodeURIComponent(match[1]), enabled);
}

export function showForServerPath(pathname: string) {
	const match = pathname.match(/^\/server\/([^/]+)(?:\/|$)/);
	return !!match && enabledServers.get(decodeURIComponent(match[1])) === true;
}

export function showForCurrentServer() {
	return showForServerPath(window.location.pathname);
}

export function clearServerAvailabilityForTests() {
	enabledServers.clear();
}
