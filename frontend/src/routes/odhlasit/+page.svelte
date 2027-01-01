<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import { forgetTiles } from '#lib/game/session.svelte.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import { onMount } from 'svelte';

	// not in a load function, which also runs when the mouse only hovers over the link
	onMount(async () => {
		forgetTiles();
		try {
			await notifications.leave().catch(() => {});
			// Safari sometimes loses the answer, signing out twice does no harm
			await api.logout().catch(() => api.logout());
		} catch (error) {
			showToast(errorText(error), 'error');
		}
		await goto('/', { refreshAll: true, replace: true });
	});
</script>

<svelte:head><title>Odhlášení – Slovosled</title></svelte:head>
