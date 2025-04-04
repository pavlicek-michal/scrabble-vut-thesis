<script>
	let { move, chosenMove, setChosenMove, tryWord } = $props();

	// random
	let id = Math.floor(Math.random() * 1000000);
</script>

<tr
	class="letters-row"
	onclick={() => {
		tryWord(move.word, move.position, move.direction, move.score);
		setChosenMove(id);
	}}
	class:chosen-move={chosenMove == id}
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
	<td class="center-align">51 %</td>
</tr>

<style>
	td:first-child {
		border-left: 1px solid #333;
	}
	td:last-child {
		border-right: 1px solid #333;
	}
	td {
		padding: 10px 0;

		font-weight: 700;

		border-bottom: 1px solid #333;

		user-select: none;
	}
	tr {
		background-color: var(--primary);

		transition: background-color 0.3s ease;
	}
	tr:hover {
		background-color: var(--brownish);

		cursor: pointer;
	}

	.table-word {
		display: flex;
		gap: 2px;

		justify-content: center;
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

	.chosen-move {
		background-color: #4a90e2 !important;
		color: white !important;
	}
</style>
