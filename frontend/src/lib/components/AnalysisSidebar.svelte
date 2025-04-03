<script>
	let { moves, decrementCurrentMove, incrementCurrentMove, tryWord } = $props();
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
					<th class="center-align">Zásobník</th>
					<th class="center-align">Výhra %</th>
				</tr>
			</thead>
			<tbody>
				{#each moves as move}
					<tr
						class="letters-row"
						onclick={() => {
							tryWord(move.word, move.position, move.direction);
						}}
					>
						<td class="center-align">
							{#if move.direction == 'Horizontal'}
								{move.position[0] + 1}{String.fromCharCode(65 + move.position[1])}
							{:else}
								{String.fromCharCode(65 + move.position[0])}{move.position[1] + 1}
							{/if}
						</td>
						<td class="table-word">
							{#each move.word as letter}
								{#if letter == letter.toUpperCase()}
									<span class="letter-box user-added">{letter}</span>
								{:else}
									<span class="letter-box already-on-board">{letter}</span>
								{/if}
							{/each}
						</td>
						<td class="center-align">{move.score}</td>
						<td class="center-align">{move.current_rack}</td>
						<td class="center-align">51 %</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<hr />
	<div>
		<!-- Arrows to move between moves -->
		<button class="arrow-button" onclick={decrementCurrentMove}>&lt;</button>
		<button class="arrow-button" onclick={incrementCurrentMove}>&gt;</button>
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
		min-height: 100%;
		border-radius: var(--border-radius);
		box-sizing: border-box;
		padding: 20px;
		user-select: text;

		max-height: 600px;
		overflow: hidden;
	}

	.best-words-wrapper {
		flex-grow: 1; /* Allow it to take up available space */
		overflow: auto; /* Enable scrolling */
		min-height: 0; /* Important for flexbox scrolling */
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
	td:first-child {
		border-left: 1px solid #333;
	}
	td:last-child {
		border-right: 1px solid #333;
	}
	td {
		padding: 10px 0;

		font-weight: 700;
	}
	tbody tr {
		background-color: var(--primary);

		transition: background-color 0.3s ease;
	}
	tbody tr:hover {
		background-color: var(--brownish);

		cursor: pointer;
	}

	.table-word {
		display: flex;
		gap: 2px;

		justify-content: center;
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

	.letter-box {
		display: inline-block;
		width: 30px;
		height: 30px;
		line-height: 30px;
		text-align: center;
		font-weight: bold;
		font-size: 20px;

		background-color: var(--letter-green);
		border: 1.5px solid var(--letter-dark-green);
		border-bottom: 4px solid var(--letter-dark-green);
		border-radius: var(--border-radius);

		color: #fff;
	}
	.user-added {
		background-color: #1d9718;
		border: 1.5px solid var(--letter-green);
		border-bottom: 4px solid var(--letter-green);
	}

	.center-align {
		text-align: center;
	}
</style>
