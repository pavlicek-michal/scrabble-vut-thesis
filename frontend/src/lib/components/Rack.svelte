<script>
	import Tile from './Tile.svelte';
</script>

<div id="player-section">
	<div id="player-letters">
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
		<div class="player-letter-wrapper">
			<Tile letter="A" />
		</div>
	</div>
</div>

<style>
	#player-section {
		width: 100%;

		display: flex;
		flex-direction: column;
	}

	#player-letters {
		display: flex;
		justify-content: space-around;
		align-items: center;
		gap: 12px;
		width: fit-content;

		box-sizing: border-box;
		border-radius: var(--border-radius);

		position: relative;

		user-select: none;
		z-index: 20;

		background-color: var(--dull-orange);

		padding: 10px;
	}

	.player-letter-wrapper {
		display: flex;
		justify-content: center;
		align-items: center;

		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);
	}
</style>
