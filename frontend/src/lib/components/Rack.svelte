<script>
	import Tile from './Tile.svelte';

	import tick from '$lib/images/icons/tick.png';
	import cancel from '$lib/images/icons/cancel.png';
	import random from '$lib/images/icons/random.png';
	import person from '$lib/images/icons/person.png';
	import flag from '$lib/images/icons/flag.png';
	import chat from '$lib/images/icons/chat.png';
	import { tilesStore } from '$lib/stores/tilesStore.svelte';
	import { isPlacementValid } from '$lib/game/tilePlacement';

	const { enemyPlayer } = $props();

	let letters = $state(['A', 'B', 'C', 'D', 'E', 'F', 'G']);
	let tiles = tilesStore.existingTiles;
</script>

<div id="player-section">
	<div id="time">7:12</div>
	{#if enemyPlayer}
		<button id="chat">
			<img src={chat} alt="" />
		</button>
	{:else}
		<button id="cancel">
			<img src={cancel} alt="" />
		</button>
	{/if}
	{#if enemyPlayer}
		<button id="person">
			<img src={person} alt="" />
		</button>
	{:else}
		<button id="random">
			<img src={random} alt="" />
		</button>
	{/if}
	{#if enemyPlayer}
		<div id="player-letters">
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
			<div class="player-letter-wrapper">
				<Tile letter="" />
			</div>
		</div>
	{:else}
		<div id="player-letters">
			{#each letters as letter, index}
				<div class="player-letter-wrapper">
					<Tile {letter} bind:this={tiles[index]} />
				</div>
			{/each}
		</div>
	{/if}
	{#if enemyPlayer}
		<button id="confirm">
			<img src={flag} alt="" />
		</button>
	{:else}
		<button
			id="confirm"
			onclick={() => {
				if (isPlacementValid(tilesStore.toBePlaced)) {
					console.log('Placement is valid');
					for (const tile of tilesStore.toBePlaced) {
						tile.placeTile();
					}
					tilesStore.toBePlaced = [];
				}
			}}
		>
			<img src={tick} alt="" />
		</button>
	{/if}
</div>

<style>
	.player-letter-wrapper:hover :global(.letter) {
		margin-top: -20px !important;
	}

	#player-section {
		/* size of gameboard */
		width: calc(15 * var(--letter-size) + 14 * 3px);
		min-width: calc(15 * var(--letter-size) + 14 * 3px);
		max-width: calc(15 * var(--letter-size) + 14 * 3px);

		display: flex;
		align-items: center;
		justify-content: center;
		gap: 5px;

		margin: 0 auto;
		padding: 5px 0;
	}

	#player-letters {
		display: flex;
		justify-content: space-around;
		align-items: center;
		gap: 5px;
		width: fit-content;

		box-sizing: border-box;
		border-radius: var(--border-radius);

		position: relative;

		user-select: none;
		z-index: 20;
	}

	.player-letter-wrapper {
		display: flex;
		justify-content: center;
		align-items: center;

		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);
	}

	button {
		min-width: calc(var(--enlarged-letter-size));
		min-height: calc(var(--enlarged-letter-size));

		display: flex;
		justify-content: center;
		align-items: center;

		border: none;
		border-radius: var(--border-radius);
		background-color: var(--primary);

		cursor: pointer;
	}

	#time {
		font-size: 34px;
		font-weight: 500;

		background-color: var(--primary);
		border-radius: var(--border-radius);

		width: 100%;
		min-height: calc(var(--enlarged-letter-size));

		display: flex;
		justify-content: center;
		align-items: center;
	}
</style>
