<script>
	import GameBoard from '$lib/components/GameBoard.svelte';
	import Rack from '$lib/components/Rack.svelte';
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
</style>
