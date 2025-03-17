<script>
	import GameBoard from '$lib/components/GameBoard.svelte';
	import Rack from '$lib/components/Rack.svelte';
	import { isPlacementValid } from '$lib/game/tilePlacement';

	import { tilesStore } from '$lib/stores/tilesStore.svelte';

	const VERTICAL = true;
	const HORIZONTAL = false;
</script>

<main>
	<Rack enemyPlayer={true} />
	<GameBoard />
	<Rack enemyPlayer={false} />
</main>

<style>
	:global(body) {
		overflow-y: hidden;
	}

	main {
		background-color: var(--bg-color);
		height: 100%;
	}
</style>
