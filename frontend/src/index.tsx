import { faCodeBranch } from "@fortawesome/free-solid-svg-icons";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { axiosInstance } from "@/api/axios.ts";
import { Extension, type ExtensionContext } from "shared";
import ConfigurationPage from "./ConfigurationPage.tsx";
import VersionChangerPage from "./VersionChangerPage.tsx";
import { captureServerAvailability, showForCurrentServer } from "./routeVisibility.ts";

class VersionChangerExtension extends Extension {
	public cardConfigurationPage = ConfigurationPage;
	public cardIcon = <img src="/ily_gfs_versionchanger_icon.jpg" alt="Version Changer" width={34} height={34} style={{ borderRadius: 7 }} />;
	public initialize(ctx: ExtensionContext): void {
		axiosInstance.interceptors.response.use((response) => {
			captureServerAvailability(response.config.url, response.data);
			return response;
		});
		ctx.extensionRegistry.permissionIcons.addServerPermissionIcon(
			"version-changer",
			<FontAwesomeIcon icon={faCodeBranch} />,
		);
		ctx.extensionRegistry.routes.addServerRoute({
			name: "Minecraft Versions",
			path: "/minecraft/versions",
			icon: faCodeBranch,
			element: VersionChangerPage,
			permission: "version-changer.view",
			filter: showForCurrentServer,
		});
	}
}

export default new VersionChangerExtension();
