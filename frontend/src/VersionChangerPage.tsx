import {
	Alert, Badge, Button, Group, Image, Loader, Modal, Paper, Select, SimpleGrid,
	Stack, Switch, Text, TextInput, Title,
} from "@mantine/core";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { faArrowLeft, faCodeBranch, faDownload } from "@fortawesome/free-solid-svg-icons";
import { useEffect, useMemo, useState } from "react";
import ServerContentContainer from "@/elements/containers/ServerContentContainer.tsx";
import { httpErrorToHuman } from "@/api/axios.ts";
import { useServerCan } from "@/plugins/usePermissions.ts";
import { useServerStore } from "@/stores/server.ts";
import * as api from "./api.ts";
import { displayBuild, isSnapshot, shouldShowOfflineWarning, type Build, type Installed, type SoftwareType, type Version } from "./schemas.ts";
import { strings } from "./messages.ts";

type VersionRow = Version & { version: string };

export default function VersionChangerPage() {
	const uuid = useServerStore((state) => state.server.uuid);
	const powerState = useServerStore((state) => state.state);
	const canInstall = useServerCan("version-changer.install");
	const canWipe = useServerCan("version-changer.wipe");
	const [language, setLanguage] = useState<"zh-TW" | "en">("zh-TW");
	const [types, setTypes] = useState<Record<string, SoftwareType>>({});
	const [installed, setInstalled] = useState<Installed | null>(null);
	const [kind, setKind] = useState<string | null>(null);
	const [versions, setVersions] = useState<VersionRow[] | null>(null);
	const [showSnapshots, setShowSnapshots] = useState(false);
	const [selected, setSelected] = useState<VersionRow | null>(null);
	const [builds, setBuilds] = useState<Build[] | null>(null);
	const [buildId, setBuildId] = useState<string | null>(null);
	const [wipe, setWipe] = useState(false);
	const [wipeText, setWipeText] = useState("");
	const [wipeConfirm, setWipeConfirm] = useState(false);
	const [busy, setBusy] = useState(false);
	const [loading, setLoading] = useState(true);
	const [error, setError] = useState("");
	const [notice, setNotice] = useState<string[]>([]);
	const t = strings(language);

	useEffect(() => {
		const controller = new AbortController();
		setLoading(true);
		Promise.all([api.getTypes(uuid, controller.signal), api.getInstalled(uuid, controller.signal)])
			.then(([typeView, current]) => { setLanguage(typeView.language); setTypes(typeView.types); setInstalled(current); })
			.catch((reason) => setError(httpErrorToHuman(reason)))
			.finally(() => setLoading(false));
		return () => controller.abort();
	}, [uuid]);

	useEffect(() => {
		if (!kind) { setVersions(null); return; }
		const controller = new AbortController();
		setError(""); setVersions(null);
		api.getVersions(uuid, kind, controller.signal)
			.then((data) => setVersions(Object.entries(data.builds).map(([version, value]) => ({ version, ...value })).reverse()))
			.catch((reason) => setError(httpErrorToHuman(reason)));
		return () => controller.abort();
	}, [uuid, kind]);

	useEffect(() => {
		if (!kind || !selected) { setBuilds(null); setBuildId(null); return; }
		const controller = new AbortController();
		api.getBuilds(uuid, kind, selected.version, controller.signal)
			.then((data) => { setBuilds(data.builds); setBuildId(String(data.builds[0]?.id ?? selected.latest.id)); })
			.catch((reason) => setError(httpErrorToHuman(reason)));
		return () => controller.abort();
	}, [uuid, kind, selected]);

	const installedType = installed?.build ? types[installed.build.kind] : undefined;
	const hasSnapshots = versions?.some(isSnapshot) ?? false;
	const visibleVersions = useMemo(() => (versions ?? []).filter((version) => showSnapshots || !isSnapshot(version)), [versions, showSnapshots]);

	const closeInstall = () => { if (!busy) { setSelected(null); setWipe(false); setWipeText(""); setWipeConfirm(false); } };
	const submit = async () => {
		if (!buildId) return;
		setBusy(true); setError(""); setNotice([]);
		try {
			const result = await api.install(uuid, Number(buildId), wipe);
			setNotice([t.done, ...result.warnings]);
			setInstalled(await api.getInstalled(uuid));
			setKind(null); closeInstall();
		} catch (reason) { setError(httpErrorToHuman(reason)); }
		finally { setBusy(false); setSelected(null); setWipeConfirm(false); setWipeText(""); }
	};

	return <ServerContentContainer title={t.title}>
		<Stack>
			{shouldShowOfflineWarning(powerState) && <Alert color="blue" icon={<FontAwesomeIcon icon={faCodeBranch} />}>{t.backup}</Alert>}
			{error && <Alert color="red">{error}</Alert>}
			{notice.map((message, index) => <Alert color={index === 0 ? "green" : "yellow"} key={`${index}-${message}`}>{message}</Alert>)}
			{loading ? <Group justify="center" py="xl"><Loader /></Group> : <>
				{installed?.build ? <Paper withBorder p="md">
					<Group align="flex-start"><Image src={installedType?.icon || "/ily_gfs_versionchanger_icon.jpg"} alt="" w={64} h={64} radius="md" />
						<Stack gap={3}><Title order={3}>{t.installed}: {installedType?.name || installed.build.kind}</Title>
							<Text>{installed.build.version_id ? t.minecraftVersion : t.projectVersion}: {installed.build.version_id || installed.build.project_version_id || "—"}</Text>
							<Text>{t.build}: {displayBuild(installed.build)}</Text>
						</Stack>
					</Group>
				</Paper> : <Alert color="gray">{t.unknown}</Alert>}
				{installed?.build && installed.latest && installed.build.id !== installed.latest.id && <Alert color="yellow">{t.outdated}</Alert>}

				{!kind ? <SimpleGrid cols={{ base: 1, sm: 2, lg: 3 }}>
					{Object.entries(types).map(([id, type]) => <Paper component="button" type="button" key={id} withBorder p="md" onClick={() => setKind(id)} style={{ textAlign: "left", cursor: "pointer" }}>
						<Group align="flex-start" wrap="nowrap"><Image src={type.icon || "/ily_gfs_versionchanger_icon.jpg"} alt="" w={58} h={58} radius="md" />
							<Stack gap={4}><Group gap="xs"><Text fw={700}>{type.name || id}</Text>{type.experimental && <Badge color="yellow">{t.experimental}</Badge>}{type.deprecated && <Badge color="red">{t.deprecated}</Badge>}</Group>
								<Text size="sm" c="dimmed">{type.versions.minecraft || type.versions.project} {t.versions} · {type.builds} {t.builds}</Text></Stack>
						</Group>
					</Paper>)}
					{Object.keys(types).length === 0 && <Text>{t.noTypes}</Text>}
				</SimpleGrid> : <Stack>
					<Group justify="space-between"><Button variant="light" leftSection={<FontAwesomeIcon icon={faArrowLeft} />} onClick={() => setKind(null)}>{t.back}</Button>
						{hasSnapshots && <Switch label={t.snapshots} checked={showSnapshots} onChange={(event) => setShowSnapshots(event.currentTarget.checked)} />}</Group>
					{versions === null ? <Group justify="center" py="xl"><Loader /></Group> : <SimpleGrid cols={{ base: 1, sm: 2, lg: 3 }}>
						{visibleVersions.map((version) => <Paper component="button" type="button" key={version.version} withBorder p="md" onClick={() => setSelected(version)} style={{ textAlign: "left", cursor: "pointer" }}>
							<Group justify="space-between"><Stack gap={2}><Text fw={700}>{version.version}</Text><Text size="sm" c="dimmed">{version.kind || "RELEASE"} · {version.builds} {t.builds}</Text></Stack>
								<Group gap="xs">{version.supported === false && <Badge color="red">{t.unsupported}</Badge>}{version.latest.experimental && <Badge color="yellow">{t.experimental}</Badge>}</Group></Group>
						</Paper>)}
						{visibleVersions.length === 0 && <Text>{t.noVersions}</Text>}
					</SimpleGrid>}
				</Stack>}
			</>}
		</Stack>

		<Modal opened={selected !== null} onClose={closeInstall} title={`${t.installTitle}: ${kind ?? ""} ${selected?.version ?? ""}`} centered>
			<Stack>
				{shouldShowOfflineWarning(powerState) && <Alert color="blue">{t.backup}</Alert>}
				{builds === null ? <Loader /> : <Select label={t.chooseBuild} value={buildId} data={builds.map((build) => ({ value: String(build.id), label: `${t.build} ${displayBuild(build)} [${build.experimental ? t.beta : t.stable}]` }))} onChange={setBuildId} />}
				<Switch label={t.wipe} description={t.wipeHelp} checked={wipe} disabled={!canWipe || busy} onChange={(event) => setWipe(event.currentTarget.checked)} />
				<Button leftSection={<FontAwesomeIcon icon={faDownload} />} loading={busy} disabled={!canInstall || !buildId || builds === null}
					onClick={() => wipe ? setWipeConfirm(true) : void submit()}>{t.install}</Button>
			</Stack>
		</Modal>

		<Modal opened={wipeConfirm} onClose={() => !busy && setWipeConfirm(false)} title={t.confirmWipe} centered>
			<Stack><Alert color="red">{t.confirmWipeBody}</Alert><TextInput value={wipeText} onChange={(event) => setWipeText(event.currentTarget.value)} placeholder="WIPE" />
				<Group justify="flex-end"><Button variant="default" disabled={busy} onClick={() => setWipeConfirm(false)}>{t.cancel}</Button>
					<Button color="red" loading={busy} disabled={wipeText !== "WIPE"} onClick={() => void submit()}>{t.confirmWipe}</Button></Group>
			</Stack>
		</Modal>
	</ServerContentContainer>;
}
