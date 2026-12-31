<script lang="ts">
	import Toasts from '#lib/components/Toasts.svelte';
	import { listenForInstallation } from '#lib/install.svelte.ts';
	import { onMount } from 'svelte';
	import '../global.css';

	let { children } = $props();

	onMount(listenForInstallation);
</script>

{@render children()}

<Toasts />
