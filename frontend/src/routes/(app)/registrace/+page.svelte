<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { returnPath, signIn } from '#lib/account.ts';
	import { api } from '#lib/api.ts';
	import AuthPage from '#lib/components/AuthPage.svelte';

	let nickname = $state('');
	let email = $state('');
	let password = $state('');

	async function register() {
		await api.register(nickname, email, password);
		await goto(returnPath(page.url), { refreshAll: true });
	}
</script>

<AuthPage
	title="Nový účet"
	submit="Založit účet"
	word="VÍTEJ"
	newPassword
	bind:password
	onsubmit={register}
>
	{#snippet fields()}
		<div class="field">
			<label for="nickname">Přezdívka</label>
			<input
				id="nickname"
				bind:value={nickname}
				required
				minlength="3"
				maxlength="20"
				autocomplete="nickname"
			/>
			<span class="hint">Uvidí ji soupeři.</span>
		</div>
		<div class="field">
			<label for="email">E-mail</label>
			<input type="email" id="email" bind:value={email} required autocomplete="email" />
		</div>
	{/snippet}
	{#snippet footer()}
		<p>Už účet máš? <a href={signIn(returnPath(page.url))}>Přihlas se</a>.</p>
	{/snippet}
</AuthPage>
