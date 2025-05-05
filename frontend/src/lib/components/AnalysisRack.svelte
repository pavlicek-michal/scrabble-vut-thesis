<!-- 
	@file src/lib/components/AnalysisRack.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying the analysis rack in game analysis.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// Component used as rack in game analysis

	import { LETTER_VALUES } from '$lib/game/scoreCalculation';
	import Tile from './Tile.svelte';

	let { rack, name, pointsTotal, pointsIncrement, turn } = $props();
</script>

<section>
	<div class="player-info" class:my-turn={turn}>
		<div class="info">
			<h3>{name || 'Počítač'}</h3>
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
									getValue: () => LETTER_VALUES[letter.toUpperCase()]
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
		section {
			flex-direction: column;
			gap: 10px; /* Reduced gap */
			margin-top: 10px; /* Reduced margin */
			margin-bottom: 10px; /* Reduced margin */
		}

		.player-info {
			width: 100%;
			justify-content: space-between;
			background-color: transparent;
			border: 0;
			padding: 0;
			color: #333;
			box-sizing: border-box;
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
			font-size: 18px; /* Smaller font */
			white-space: nowrap; /* Prevent name from wrapping */
			overflow: hidden;
			text-overflow: ellipsis; /* Add ellipsis for long names */
			max-width: 120px; /* Limit width for very long names */
		}

		.player-info .score {
			font-size: 24px; /* Smaller score */
		}

		.player-info .score-increment {
			font-size: 14px; /* Smaller increment */
		}

		.rack {
			width: 100%;
			gap: 5px; /* Reduced gap between tiles */
			padding: 5px; /* Reduced padding */
			justify-content: center;
			flex-wrap: wrap;
			box-sizing: border-box;
		}

		/* Add a subtle indication for the current turn */
		.my-turn {
			border-bottom: 4px solid red;
		}
	}

	@media (max-width: 480px) {
		.player-info h3 {
			font-size: 16px;
			max-width: 100px;
		}

		.player-info .score {
			font-size: 22px;
		}

		.player-info .score-increment {
			font-size: 12px;
		}

		.rack {
			gap: 3px; /* Even smaller gap for very small screens */
		}
	}
</style>
