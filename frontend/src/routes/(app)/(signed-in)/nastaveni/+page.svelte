<script lang="ts">
	import { refreshAll } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import { changeSettings, settings, type Theme } from '#lib/settings.svelte.ts';
	import InstallGuide from '#lib/components/InstallGuide.svelte';
	import NotificationHelp from '#lib/components/NotificationHelp.svelte';
	import { installation } from '#lib/install.svelte.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { playSound } from '#lib/sound.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import { untrack } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const THEMES: { value: Theme; name: string }[] = [
		{ value: 'system', name: 'Automaticky' },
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
		<fieldset class="segments">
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
			<span>Zvuky při hře</span>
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
				<span>Upozornění na tomhle zařízení</span>
			</label>
			<NotificationHelp />
		{/if}
		{#if data.mail.available}
			<label class="switch">
				<input type="checkbox" bind:checked={() => data.mail.enabled, switchMail} />
				<span>E-mail, když pár minut nehraješ</span>
			</label>
		{/if}
	</section>

	<section>
		<h2>Účet</h2>
		<p class="soft">{data.user.email}</p>
		<form onsubmit={(e) => save(e, () => api.rename(nickname), 'Přezdívka je změněná.')}>
			<div class="field">
				<label for="nickname">Přezdívka</label>
				<input id="nickname" bind:value={nickname} required minlength="3" maxlength="20" />
			</div>
			{#if nickname.trim() !== data.user.nickname}
				<button class="button primary">Změnit přezdívku</button>
			{/if}
		</form>
		<details>
			<summary>Změna hesla</summary>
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
				<button class="button primary">Změnit heslo</button>
			</form>
		</details>
		<a class="button" href="/odhlasit">Odhlásit se</a>
	</section>
	<p class="soft">
		Slovosled je bakalářská práce <a href="https://michal-pavlicek.cz">Michala Pavlíčka</a>, VUT FIT
		v Brně. Slovní tvary jsou z&nbsp;velké části z&nbsp;<a href="https://ufal.mff.cuni.cz/morfflex">
			MorfFlex CZ
		</a>
		(Hajič a&nbsp;kol., Univerzita Karlova), upraveno, licence
		<a href="https://creativecommons.org/licenses/by-nc-sa/4.0/deed.cs">
			CC&nbsp;BY-NC-SA&nbsp;4.0
		</a>.
	</p>
</main>

<style>
	main {
		display: grid;
		gap: 1.2rem;
		max-width: 32rem;
		margin-inline: auto;
		padding: 28px 16px 56px;
	}
	section {
		display: grid;
		gap: 1rem;
		padding: 1.1rem 1rem;
		border-radius: 14px;
		background-color: var(--surface);
	}
	section > :global(.button) {
		justify-self: start;
	}
	fieldset {
		margin: 0;
		border: 0;
	}
	.soft {
		color: var(--ink-soft);
		font-size: 0.95rem;
	}
	form {
		display: grid;
		gap: 0.8rem;
	}
	form .button {
		justify-self: start;
	}
	summary {
		padding-block: 0.3rem;
		color: var(--link);
	}
	details form {
		padding-top: 0.6rem;
	}
	.switch {
		display: flex;
		flex-direction: row-reverse;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		min-height: 32px;
		cursor: pointer;
	}
	.switch input {
		flex: none;
		width: 50px;
		height: 30px;
		margin: 0;
		border-radius: 15px;
		background-color: var(--soft-hover);
		appearance: none;
		cursor: pointer;
		transition: background-color 0.15s;
	}
	.switch input::before {
		content: '';
		display: block;
		width: 24px;
		height: 24px;
		margin: 3px;
		border-radius: 50%;
		background-color: #fff;
		box-shadow: 0 1px 3px rgb(0 0 0 / 0.3);
		transition: translate 0.15s;
	}
	.switch input:checked {
		background-color: var(--tile);
	}
	.switch input:checked::before {
		translate: 20px;
	}
</style>
