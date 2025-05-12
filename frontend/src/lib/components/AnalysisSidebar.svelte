<!-- 
	@file src/lib/components/AnalysisSidebar.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying the analysis sidebar in the game
	@details This component displays the best words for the current move in the game.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// component that is displayed during analysis on the side

	import AnalysisMove from './AnalysisMove.svelte';
	import arrow from '$lib/images/icons/arrow.png';
	import arrowFast from '$lib/images/icons/arrow_fast.png';

	let {
		moves,
		goToStart,
		decrementCurrentMove,
		incrementCurrentMove,
		goToEnd,
		tryWord,
		setChosenMove,
		chosenMove,
		currentMove,
		gameMoves,
		loading,
		deepAnalysis = $bindable()
	} = $props();
</script>

<section class="game-sidebar">
	<h2>Nejlepší slova v současném tahu</h2>

	<div class="best-words-wrapper">
		<table>
			<thead>
				<tr class="header-row">
					<th class="center-align">Souř.</th>
					<th class="center-align">Slovo</th>
					<th class="center-align">Skóre</th>
					<th class="center-align">Hodnota</th>
					<th class="center-align">Zásobník</th>
				</tr>
			</thead>
			<tbody>
				{#if loading}
					<tr class="loading-row">
						<td class="loading-cell" colspan="5">
							<div class="loading-container">
								<div class="spinner"></div>
								<span class="loading-text">Načítání...</span>
							</div>
						</td>
					</tr>
				{:else}
					{#each moves as move}
						<AnalysisMove {move} {chosenMove} {setChosenMove} {tryWord} />
					{/each}
				{/if}
			</tbody>
		</table>
	</div>
	<div class="button-wrapper">
		<!-- Arrows to move between moves -->
		<button class="arrow-button" onclick={goToStart} disabled={currentMove == 0}>
			<img src={arrowFast} id="arrow-left" alt="Arrow left" width="50px" />
		</button>
		<button class="arrow-button" onclick={decrementCurrentMove} disabled={currentMove == 0}>
			<img src={arrow} id="arrow-left" alt="Arrow left" width="50px" />
		</button>
		<button
			class="arrow-button"
			onclick={incrementCurrentMove}
			disabled={currentMove == gameMoves?.length}
		>
			<img src={arrow} alt="Arrow right" width="50px" />
		</button>
		<button class="arrow-button" onclick={goToEnd} disabled={currentMove == gameMoves?.length}>
			<img src={arrowFast} alt="Arrow right" width="50px" />
		</button>
	</div>

	<p id="current-move">Tah {currentMove}/{gameMoves?.length}</p>
	<div class="deep-analysis">
		<input type="checkbox" name="deepAnalysis" id="deepAnalysis" bind:checked={deepAnalysis} />
		<label for="deepAnalysis"
			>Hluboká analýza (trvá až 2 minuty na tah, MC=Monte Carlo, AB=Alfa-beta)</label
		>
	</div>
</section>

<style>
	h2 {
		font-weight: 700;
		text-align: center;
		margin: 0;
		color: black;
	}

	.game-sidebar {
		display: flex;
		flex-direction: column;
		gap: 5px;
		background-color: #fff;
		width: 600px;
		min-height: calc(100% - 20px);
		border-radius: var(--border-radius);
		box-sizing: border-box;
		padding: 20px;
		user-select: text;

		max-height: 600px;
		overflow: hidden;

		margin-top: 20px;
	}

	.best-words-wrapper {
		flex-grow: 1;
		overflow: auto;
		min-height: 0;
	}

	table {
		border-collapse: collapse;
		font-family: Arial, sans-serif;
		box-sizing: border-box;

		width: 100%;
	}

	tr {
		box-sizing: border-box;
		border-bottom: 1px solid #333;
	}

	th {
		border: none;
		font-weight: lighter;
		font-size: 12px;
	}

	.header-row {
		font-weight: bold;

		height: 20px;
	}

	.center-align {
		text-align: center;
	}

	.button-wrapper {
		display: flex;
		justify-content: center;
		gap: 7px;

		margin-top: 10px;
	}

	.arrow-button {
		background-color: #1e90ff;
		color: #333;
		border: 3px solid #333;
		padding: 10px 24px;
		cursor: pointer;
		border-radius: var(--border-radius);
		font-size: 24px;
		font-weight: bold;

		display: flex;

		height: max-content;

		transition: background-color 0.3s ease;
		user-select: none;
	}
	.arrow-button:hover {
		background-color: #1e90ffcc;
	}
	.arrow-button:disabled {
		background-color: #999;
		color: #999;
		cursor: not-allowed;
		filter: brightness(0.5);
	}
	.arrow-button:active {
		background-color: var(--brownish);
		transform: scale(0.95);
	}
	.arrow-button img {
		height: 30px;

		filter: brightness(0) invert(1);
	}
	#arrow-left {
		transform: rotate(180deg);
	}

	.loading-row {
		border-bottom: none;
	}

	.loading-cell {
		text-align: center;
		vertical-align: middle;
		padding: 20px 0;
	}

	.loading-container {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
	}

	.loading-text {
		color: #333;
		font-size: 18px;
	}

	.spinner {
		width: 40px;
		height: 40px;
		border: 6px solid rgba(0, 0, 0, 0.1);
		border-radius: 50%;
		border-top: 6px solid var(--primary);
		animation: spin 1s linear infinite;
	}

	#current-move {
		text-align: center;
		font-size: 16px;
		color: #333;
		margin-top: 5px;
		margin-bottom: 0;
	}

	@keyframes spin {
		0% {
			transform: rotate(0deg);
		}
		100% {
			transform: rotate(360deg);
		}
	}

	@media (max-width: 768px) {
		.game-sidebar {
			width: 100%;
			max-height: none;
			padding: 15px 10px; /* Reduced padding */
			margin-top: 10px; /* Reduced margin */
			overflow-y: auto;
		}

		h2 {
			font-size: 1.2rem; /* Smaller heading on mobile */
			margin-bottom: 10px;
		}

		.best-words-wrapper {
			max-height: 300px; /* Limit height on mobile */
		}

		table {
			font-size: 0.9rem; /* Slightly smaller text */
		}

		.loading-text {
			font-size: 16px; /* Smaller loading text */
		}

		.spinner {
			width: 30px; /* Smaller spinner */
			height: 30px;
			border-width: 4px;
		}

		.arrow-button {
			padding: 3px 12px; /* Smaller buttons */
			font-size: 20px;
		}
	}

	@media (max-width: 480px) {
		.game-sidebar {
			padding: 10px 5px; /* Even smaller padding for very small screens */
		}

		h2 {
			font-size: 1.1rem;
		}

		.best-words-wrapper {
			max-height: 250px;
		}
	}
</style>
