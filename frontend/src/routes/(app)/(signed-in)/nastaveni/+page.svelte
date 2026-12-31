<script lang="ts">
	import { refreshAll } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import { changeSettings, settings, type Theme } from '#lib/settings.svelte.ts';
	import InstallGuide from '#lib/components/InstallGuide.svelte';
	import { installation } from '#lib/install.svelte.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { playSound } from '#lib/sound.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import { untrack } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const THEMES: { value: Theme; name: string }[] = [
		{ value: 'system', name: 'Podle zařízení' },
		{ value: 'light', name: 'Světlý' },
		{ value: 'dark', name: 'Tmavý' }
	];
	let nickname = $state(untrack(() => data.user.nickname));
	let current = $state('');
	let next = $state('');

	async function change(action: () => Promise<unknown>) {
		try {
			await action();
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}
	const switchNotifications = (on: boolean) =>
		void change(() => (on ? notifications.enable() : notifications.disable()));
	const switchMail = (on: boolean) =>
		void change(async () => {
			await api.setMail(on);
			await refreshAll();
		});

	async function save(event: SubmitEvent, change: () => Promise<unknown>, done: string) {
		event.preventDefault();
		try {
			await change();
			await refreshAll();
			showToast(done);
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}
</script>

<svelte:head><title>Nastavení – Slovosled</title></svelte:head>

<main>
	<h1>Nastavení</h1>

	<section>
		<h2>Vzhled a zvuky</h2>
		<fieldset>
			<legend class="visually-hidden">Vzhled</legend>
			{#each THEMES as { value, name } (value)}
				<label>
					<input
						type="radio"
						name="theme"
						checked={settings.theme === value}
						onchange={() => changeSettings({ theme: value })}
					/>
					{name}
				</label>
			{/each}
		</fieldset>
		<label class="switch">
			<input
				type="checkbox"
				checked={settings.sounds}
				onchange={(event) => {
					changeSettings({ sounds: event.currentTarget.checked });
					playSound('turn');
				}}
			/>
			Zvuky při hře
		</label>
	</section>

	<section>
		<h2>Když jsi na tahu</h2>
		{#if notifications.status === 'unsupported'}
			<p>
				{#if installation.way}
					Upozornění fungují v nainstalované aplikaci.
				{:else}
					Tenhle prohlížeč upozornění neumí.
				{/if}
			</p>
			<InstallGuide />
		{:else if notifications.status === 'denied'}
			<p>Upozornění máš zakázaná v nastavení telefonu nebo prohlížeče. Povolíš je jen tam.</p>
		{:else}
			<label class="switch">
				<input
					type="checkbox"
					bind:checked={() => notifications.status === 'on', switchNotifications}
				/>
				Upozornění na tomhle zařízení
			</label>
		{/if}
		{#if data.mail.available}
			<label class="switch">
				<input type="checkbox" bind:checked={() => data.mail.enabled, switchMail} />
				E-mail, když pár minut nehraješ
			</label>
		{/if}
	</section>

	<section>
		<h2>Účet</h2>
		<p>{data.user.email}</p>
		<form onsubmit={(e) => save(e, () => api.rename(nickname), 'Přezdívka je změněná.')}>
			<div class="field">
				<label for="nickname">Přezdívka</label>
				<input id="nickname" bind:value={nickname} required minlength="3" maxlength="20" />
			</div>
			<button class="button" disabled={nickname.trim() === data.user.nickname}>
				Změnit přezdívku
			</button>
		</form>
		<form
			onsubmit={(e) =>
				save(
					e,
					async () => {
						await api.changePassword(current, next);
						current = next = '';
					},
					'Heslo je změněné. Na ostatních zařízeních se přihlas znovu.'
				)}
		>
			<input
				class="visually-hidden"
				value={data.user.email}
				autocomplete="username"
				readonly
				tabindex="-1"
				aria-label="E-mail"
			/>
			<div class="field">
				<label for="current">Současné heslo</label>
				<input
					id="current"
					type="password"
					bind:value={current}
					required
					autocomplete="current-password"
				/>
			</div>
			<div class="field">
				<label for="new">Nové heslo</label>
				<input
					id="new"
					type="password"
					bind:value={next}
					required
					minlength="6"
					autocomplete="new-password"
				/>
			</div>
			<button class="button">Změnit heslo</button>
		</form>
		<a class="button" href="/odhlasit">Odhlásit se</a>
	</section>
</main>

<style>
	main {
		display: grid;
		gap: 2rem;
		max-width: 34rem;
		margin-inline: auto;
		padding: 32px 20px 56px;
	}
	section {
		display: grid;
		justify-items: start;
		gap: 0.9rem;
	}
	fieldset {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem 1.4rem;
		margin: 0;
		padding: 0;
		border: 0;
	}
	form {
		display: grid;
		justify-items: start;
		gap: 0.8rem;
		width: 100%;
		margin-bottom: 0.8rem;
	}
	.field {
		width: 100%;
	}
	input[type='radio'],
	input[type='checkbox'] {
		width: 1.15em;
		height: 1.15em;
		vertical-align: -0.2em;
	}
</style>
