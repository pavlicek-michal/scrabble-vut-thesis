<script lang="ts">
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import AuthPage from '#lib/components/AuthPage.svelte';

	let email = $state('');
	let password = $state('');

	async function login() {
		await api.login(email, password);
		await goto('/', { refreshAll: true });
	}
</script>

<AuthPage title="Přihlášení" submit="Přihlásit se" word="ZPĚT" bind:password onsubmit={login}>
	{#snippet fields()}
		<div class="field">
			<label for="email">E-mail</label>
			<input type="email" id="email" bind:value={email} required autocomplete="email" />
		</div>
	{/snippet}
	{#snippet footer()}
		<p>Nemáš účet? <a href="/registrace">Založ si ho</a>, nebo <a href="/">hraj bez něj</a>.</p>
	{/snippet}
</AuthPage>
