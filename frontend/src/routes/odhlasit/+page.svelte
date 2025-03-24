<script>
	import { browser } from '$app/environment';
	import { goto } from '$app/navigation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	onMount(() => {
		userStore.nickname = null;
		userStore.avatar = null;
		userStore.id = null;
		userStore.email = null;

		goto('/');
	});
</script>
