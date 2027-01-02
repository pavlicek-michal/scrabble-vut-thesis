<script lang="ts">
	import type { PageProps } from './$types';
	import AnalysisPage from './AnalysisPage.svelte';

	let { data }: PageProps = $props();
</script>

{#key data.game.id}
	<AnalysisPage game={data.game} saved={data.saved} />
{/key}
