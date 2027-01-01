<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import Dialog from './Dialog.svelte';

	let { onclose }: { onclose: () => void } = $props();

	let name = $state('');
	let error: string | null = $state(null);
	let starting = $state(false);

	async function create(event: SubmitEvent) {
		event.preventDefault();
		starting = true;
		try {
			await goto(`/liga/${(await api.createLeague(name)).id}`);
		} catch (cause) {
			error = errorText(cause);
		} finally {
			starting = false;
		}
	}
</script>

<Dialog title="Nová liga" {onclose}>
	<p>
		Každý hraje s každým. Když hra skončí, začne sama další, a v tabulce je vidět, kdo jak stojí.
	</p>
	<form onsubmit={create}>
		<div class="field">
			<label for="league-name">Název</label>
			<input id="league-name" bind:value={name} required maxlength="30" autocomplete="off" />
		</div>
		{#if error}<p class="form-error" role="alert">{error}</p>{/if}
		<div class="buttons">
			<button class="button primary" disabled={starting}>Založit</button>
			<button class="button" type="button" onclick={onclose}>Zrušit</button>
		</div>
	</form>
</Dialog>

<style>
	form {
		display: grid;
		gap: 0.9rem;
	}
</style>
