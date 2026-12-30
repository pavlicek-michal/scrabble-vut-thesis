<script lang="ts">
	// Common look and behaviour of the sign in and registration pages
	import { errorText } from '#lib/api.ts';
	import type { Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	import TileWord from './TileWord.svelte';

	type Props = {
		title: string;
		submit: string;
		password: string;
		newPassword?: boolean;
		/** Sends the form. Its errors are shown to the user. */
		onsubmit: () => Promise<void>;
		/** Fields above the password. */
		fields: Snippet;
		footer: Snippet;
		/** Written with tiles. */
		word: string;
	};
	let {
		title,
		submit,
		password = $bindable(),
		newPassword = false,
		onsubmit,
		fields,
		footer,
		word
	}: Props = $props();

	let busy = $state(false);
	let error = $state('');
	let visible = $state(false);

	async function send(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = '';
		try {
			await onsubmit();
		} catch (cause) {
			error = errorText(cause);
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>{title} – Slovosled</title></svelte:head>

<main>
	<TileWord {word} size="min(3.4rem, 12vw)" />
	<h1>{title}</h1>
	<form onsubmit={send}>
		{@render fields()}
		<div class="field">
			<label for="password">Heslo</label>
			<div class="password">
				<input
					type={visible ? 'text' : 'password'}
					id="password"
					bind:value={password}
					required
					minlength={newPassword ? 6 : undefined}
					autocomplete={newPassword ? 'new-password' : 'current-password'}
				/>
				<button
					type="button"
					onclick={() => (visible = !visible)}
					aria-label={visible ? 'Skrýt znaky' : 'Zobrazit znaky'}
				>
					<Icon name={visible ? 'eye' : 'eye-off'} />
				</button>
			</div>
			{#if newPassword}<span class="hint">Aspoň 6 znaků.</span>{/if}
		</div>
		{#if error}<p class="form-error" role="alert">{error}</p>{/if}
		<button class="button primary" disabled={busy}>{submit}</button>
	</form>
	{@render footer()}
</main>

<style>
	main {
		display: grid;
		gap: 1.4rem;
		align-content: center;
		width: min(100%, 25rem);
		min-height: calc(100dvh - var(--topbar));
		margin-inline: auto;
		padding: 24px 16px 60px;
	}
	form {
		display: grid;
		gap: 1rem;
	}
	.password {
		position: relative;
	}
	.password input {
		padding-right: 3rem;
	}
	.password button {
		position: absolute;
		inset: 0 0 0 auto;
		display: grid;
		place-items: center;
		width: 3rem;
		border: 0;
		background: none;
		color: var(--ink-soft);
	}
</style>
