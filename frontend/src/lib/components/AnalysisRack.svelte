<script>
	import { LETTER_VALUES } from '$lib/game/scoreCalculation';
	import Tile from './Tile.svelte';

	let { rack, name, pointsTotal, pointsIncrement, turn } = $props();
</script>

<section>
	<div class="player-info" class:my-turn={turn}>
		<div class="info">
			<h3>{name}</h3>
		</div>
		<div class="score">{pointsTotal}</div>
		<div class="score-increment">+{pointsIncrement}</div>
	</div>
	<div class="rack">
		{#if rack}
			{#if typeof rack == 'string'}
				{#each rack as letter}
					<Tile
						{letter}
						onBoard={true}
						tile={{ getValue: () => LETTER_VALUES[letter.toUpperCase()] }}
					/>
				{/each}
			{:else}
				{#each Object.entries(rack) as [letter, num]}
					{#if letter}
						{#each Array(num) as _}
							<Tile
								{letter}
								onBoard={true}
								tile={{
									getValue: () => {
										return 1;
									}
								}}
							/>
						{/each}
					{/if}
				{/each}
			{/if}
		{/if}
	</div>
</section>

<style>
	section {
		display: flex;
		width: 100%;
		justify-content: space-between;

		align-items: center;
		gap: 20px;
		margin-top: 20px;
		margin-bottom: 20px;
	}

	.player-info {
		display: flex;
		align-items: center;

		border: 4px solid var(--primary);
		background-color: var(--brownish);
		border-radius: var(--border-radius);

		padding: 10px;

		gap: 15px;

		height: 100%;

		width: max-content;
	}

	.info h3 {
		margin: 0;
		font-size: 24px;
		font-weight: 500;
	}
	.score {
		font-size: 34px;
		font-weight: bold;

		align-self: flex-start;

		line-height: 32px;
	}
	.score-increment {
		font-size: 18px;
		font-weight: 600;
		align-self: flex-start;
		line-height: 32px;
		color: var(--letter-green);
	}
	.rack {
		display: flex;
		gap: 10px;

		background-color: var(--brownish);

		padding: 7px 10px;
		border-radius: var(--border-radius);
	}
	.my-turn {
		background-color: var(--letter-green);
		color: white;
	}
	.my-turn .score-increment {
		color: white;
	}

	@media (max-width: 767px) {
		.rack {
			width: 100%;
		}

		section {
			display: flex;
			flex-direction: column;
			gap: 0;
		}
		.player-info {
			width: 100%;
			justify-content: space-between;

			background-color: transparent;
			border: 0;
			padding: 0;

			color: #333;
		}
		.score-increment {
			color: var(--letter-green) !important;
		}
		.player-info .info {
			flex-grow: 1;
			text-align: left;
		}
		.player-info .score {
			flex-grow: 0;
			text-align: center;
		}
		.player-info .score-increment {
			flex-grow: 0;
			text-align: center;
		}
		.player-info h3 {
			font-size: 20px;
		}
		.player-info .score {
			font-size: 28px;
		}
		.player-info .score-increment {
			font-size: 16px;
		}
		.player-info {
			gap: 10px;
		}
		.rack {
			gap: 5px;
		}
	}
</style>
