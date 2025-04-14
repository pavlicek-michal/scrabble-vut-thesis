<script>
	import AnalysisMove from './AnalysisMove.svelte';

	let {
		moves,
		decrementCurrentMove,
		incrementCurrentMove,
		tryWord,
		setChosenMove,
		chosenMove,
		currentMove,
		gameMoves,
		loading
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
				</tr>
			</thead>
			<tbody>
				{#if loading}
					<tr class="loading-row">
						<td class="loading-cell" colspan="3">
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
	<hr />
	<div class="button-wrapper">
		<!-- Arrows to move between moves -->
		<button class="arrow-button" onclick={decrementCurrentMove} disabled={currentMove == 0}
			>&lt;</button
		>
		<button
			class="arrow-button"
			onclick={incrementCurrentMove}
			disabled={currentMove == gameMoves?.length}
		>
			&gt;
		</button>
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
	}

	.arrow-button {
		background-color: var(--primary);
		color: #333;
		border: none;
		padding: 5px 16px;
		cursor: pointer;
		border-radius: var(--border-radius);
		font-size: 24px;
		font-weight: bold;

		transition: background-color 0.3s ease;
		user-select: none;
	}
	.arrow-button:hover {
		background-color: var(--brownish);
	}
	.arrow-button:disabled {
		background-color: #ccc;
		color: #999;
		cursor: not-allowed;
	}
	.arrow-button:active {
		background-color: var(--brownish);
		transform: scale(0.95);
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
			max-height: calc(100% - 20px);
		}
	}
</style>
