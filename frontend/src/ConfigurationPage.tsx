import {
	Alert, Badge, Button, Checkbox, Group, Image, MultiSelect, Paper, PasswordInput,
	Select, Stack, Text, TextInput, Title,
} from "@mantine/core";
import { useEffect, useState } from "react";
import { httpErrorToHuman } from "@/api/axios.ts";
import { getAdminTypes, getEggs, getSettings, saveSettings } from "./api.ts";
import type { Egg, Settings, SoftwareType } from "./schemas.ts";
import { strings } from "./messages.ts";

export default function ConfigurationPage() {
	const [settings, setSettings] = useState<Settings | null>(null);
	const [eggs, setEggs] = useState<Egg[]>([]);
	const [availableTypes, setAvailableTypes] = useState<Record<string, SoftwareType>>({});
	const [key, setKey] = useState("");
	const [clearKey, setClearKey] = useState(false);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState("");
	const [saved, setSaved] = useState(false);
	const t = strings(settings?.language ?? "zh-TW");

	useEffect(() => {
		let active = true;
		Promise.all([getSettings(), getEggs()])
			.then(async ([next, nextEggs]) => {
				if (!active) return;
				setSettings(next);
				setEggs(nextEggs);
				try {
					const types = await getAdminTypes();
					if (active) setAvailableTypes(types.types);
				} catch (reason) {
					if (active) setError(httpErrorToHuman(reason));
				}
			})
			.catch((reason) => active && setError(httpErrorToHuman(reason)));
		return () => { active = false; };
	}, []);

	const update = (next: Partial<Settings>) => {
		if (settings) setSettings({ ...settings, ...next });
		setSaved(false);
	};
	const moveType = (index: number, delta: number) => {
		if (!settings) return;
		const next = [...settings.allowed_types];
		const target = index + delta;
		if (target < 0 || target >= next.length) return;
		[next[index], next[target]] = [next[target], next[index]];
		update({ allowed_types: next });
	};
	const save = async () => {
		if (!settings) return;
		setBusy(true); setError(""); setSaved(false);
		try {
			setSettings(await saveSettings(settings, key, clearKey));
			setKey(""); setClearKey(false); setSaved(true);
		} catch (reason) { setError(httpErrorToHuman(reason)); }
		finally { setBusy(false); }
	};
	const eggOptions = [
		...eggs,
		...(settings?.enabled_egg_uuids ?? []).filter((id) => !eggs.some((egg) => egg.uuid === id)).map((uuid) => ({ uuid, label: uuid })),
	];
	const typeOptions = Object.entries(availableTypes).map(([value, data]) => ({ value, label: data.name || value }));

	return <Stack>
		<Image src="/ily_gfs_versionchanger_banner.jpg" alt="Minecraft Version Changer" h={220} radius="md" fit="cover" />
		<Title order={2}>{t.adminTitle}</Title>
		{error && <Alert color="red">{error}</Alert>}
		{saved && <Alert color="green">{t.saved}</Alert>}
		{!settings ? <Text>{t.loading}</Text> : <Paper withBorder p="lg">
			<Stack>
				<Select label={t.language} value={settings.language} data={[{ value: "zh-TW", label: "繁體中文" }, { value: "en", label: "English" }]}
					disabled={busy} onChange={(value) => update({ language: value === "en" ? "en" : "zh-TW" })} />
				<MultiSelect label={t.enabledEggs} description={t.eggsHelp} searchable data={eggOptions.map((egg) => ({ value: egg.uuid, label: egg.label }))}
					value={settings.enabled_egg_uuids} disabled={busy} onChange={(enabled_egg_uuids) => update({ enabled_egg_uuids })} />
				<MultiSelect label={t.allowedTypes} description={t.typesHelp} searchable clearable data={typeOptions}
					value={settings.allowed_types} disabled={busy} onChange={(allowed_types) => update({ allowed_types })} />
				{settings.allowed_types.map((kind, index) => <Paper key={kind} withBorder p="xs">
					<Group justify="space-between"><Text>{index + 1}. {availableTypes[kind]?.name || kind}</Text><Group gap="xs">
						<Button size="compact-xs" variant="light" disabled={busy || index === 0} onClick={() => moveType(index, -1)}>{t.up}</Button>
						<Button size="compact-xs" variant="light" disabled={busy || index === settings.allowed_types.length - 1} onClick={() => moveType(index, 1)}>{t.down}</Button>
					</Group></Group>
				</Paper>)}
				<TextInput label={t.apiUrl} value={settings.api_base_url} disabled={busy} onChange={(event) => update({ api_base_url: event.currentTarget.value })} />
				<PasswordInput label={t.apiKey} value={key} autoComplete="new-password" disabled={busy || clearKey}
					onChange={(event) => { setKey(event.currentTarget.value); setSaved(false); }} />
				{settings.api_key_configured && <Group><Badge color="green">{t.keySaved}</Badge><Checkbox label={t.clearKey} checked={clearKey} disabled={busy}
					onChange={(event) => { setClearKey(event.currentTarget.checked); setSaved(false); }} /></Group>}
				<Group justify="flex-end"><Button loading={busy} onClick={save}>{t.save}</Button></Group>
			</Stack>
		</Paper>}
	</Stack>;
}

