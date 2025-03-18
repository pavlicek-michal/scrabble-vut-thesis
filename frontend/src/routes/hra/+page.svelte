<script>
	import GameBoard from '$lib/components/GameBoard.svelte';
	import GameInfo from '$lib/components/GameInfo.svelte';
	import Rack from '$lib/components/Rack.svelte';
</script>

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<GameBoard />
			<Rack />
		</section>

		<GameInfo />
	</div>
</main>

<style>
	:global(body) {
		overflow-y: hidden;
	}

	main {
		background-color: var(--bg-color);
		padding-top: 5px;
		height: 100%;
		width: 100%;

		display: flex;
		align-items: center;
		justify-content: center;
	}

	.game-container {
		display: grid;
		grid-template-columns: auto auto;
		grid-auto-rows: 1fr;
		/* justify-content: center; */
		/* align-items: center; */
		gap: 25px;
	}

	.gameplay-area {
		align-self: flex-start;
	}
</style>
