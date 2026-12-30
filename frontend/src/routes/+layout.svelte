<script lang="ts">
	import Toasts from '#lib/components/Toasts.svelte';
	import '../global.css';

	let { children } = $props();
</script>

{@render children()}

<Toasts />
