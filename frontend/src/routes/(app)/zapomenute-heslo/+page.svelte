<script lang="ts">
	// Asks for a link by e-mail. The link leads here too, with a code after the #.
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, errorText } from '#lib/api.ts';

	const token = $derived(page.url.hash.slice(1));
	let email = $state('');
	let password = $state('');
	let sending = $state(false);
	let sent = $state(false);
	let error: string | null = $state(null);

	async function onsubmit(event: SubmitEvent) {
		event.preventDefault();
		sending = true;
		error = null;
		try {
			if (token) {
				await api.resetPassword(token, password);
				await goto('/', { refreshAll: true, replace: true });
			} else {
				await api.forgotPassword(email);
				sent = true;
			}
		} catch (cause) {
			error = errorText(cause);
		} finally {
			sending = false;
		}
	}
</script>

<svelte:head>
	<title>Nové heslo – Slovosled</title>
	<meta name="referrer" content="no-referrer" />
</svelte:head>

<main>
	<h1>Nové heslo</h1>
	{#if sent}
		<p>
			Jestli má <b>{email}</b> účet, za chvíli tam přijde odkaz. Podívej se i do spamu.
		</p>
		<a href="/prihlaseni">Zpět na přihlášení</a>
	{:else}
		<form {onsubmit}>
			{#if token}
				<div class="field">
					<label for="password">Nové heslo</label>
					<input
						type="password"
						id="password"
						bind:value={password}
						required
						minlength="6"
						autocomplete="new-password"
					/>
				</div>
			{:else}
				<p>Pošleme ti odkaz, kterým si nastavíš nové.</p>
				<div class="field">
					<label for="email">E-mail</label>
					<input type="email" id="email" bind:value={email} required autocomplete="email" />
				</div>
			{/if}
			{#if error}<p class="error" role="alert">{error}</p>{/if}
			<button class="button primary" disabled={sending}>
				{token ? 'Uložit a přihlásit se' : 'Poslat odkaz'}
			</button>
		</form>
		{#if token && error}<a href="/zapomenute-heslo">Poslat nový odkaz</a>{/if}
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 26rem);
		justify-content: center;
		align-content: start;
		gap: 1.1rem;
		min-height: calc(100svh - var(--topbar));
		padding: clamp(28px, 9vh, 110px) 16px 60px;
	}
	form {
		display: grid;
		gap: 1rem;
	}
	.error {
		color: var(--error);
	}
</style>
