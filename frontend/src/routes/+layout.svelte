<script lang="ts">
	import Toasts from '#lib/components/Toasts.svelte';
	import { listenForInstallation } from '#lib/install.svelte.ts';
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import '../global.css';

	let { children } = $props();

	onMount(listenForInstallation);

	// a tap on a notification while the app is open, see service-worker.ts
	onMount(() => {
		const open = ({ data }: MessageEvent) => {
			if (data?.open) void goto(data.open);
		};
		navigator.serviceWorker?.addEventListener('message', open);
		return () => navigator.serviceWorker?.removeEventListener('message', open);
	});
</script>

{@render children()}

<Toasts />
