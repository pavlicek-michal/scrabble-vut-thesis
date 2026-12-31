<script lang="ts">
	import Toasts from '#lib/components/Toasts.svelte';
	import { listenForInstallation } from '#lib/install.svelte.ts';
	import { beforeNavigate, goto } from '$app/navigation';
	import { updated } from '$app/state';
	import { onMount } from 'svelte';
	import '../global.css';

	let { children } = $props();

	onMount(listenForInstallation);

	// an installed app stays open for weeks, so a new version is loaded on the way to another page
	beforeNavigate(({ cancel, to, type, willUnload }) => {
		if (!updated.current || willUnload || !to || type === 'popstate') return;
		cancel();
		location.href = to.url.href;
	});

	// a tap on a notification while the app is open, see service-worker.ts
	onMount(() => {
		const open = ({ data }: MessageEvent) => {
			if (data?.open) void goto(data.open);
		};
		navigator.serviceWorker?.addEventListener('message', open);
		return () => navigator.serviceWorker?.removeEventListener('message', open);
	});
</script>

<!-- buttons that are links and pictures would be pulled out of the page; letters don't use this -->
<svelte:document ondragstart={(event) => event.preventDefault()} />

{@render children()}

<Toasts />
