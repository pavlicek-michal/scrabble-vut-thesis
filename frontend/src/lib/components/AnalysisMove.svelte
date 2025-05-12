<!-- 
	@file src/lib/components/AnalysisMove.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying a move in the analysis table.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// component for a move within the sidebar
	// displays the move in a table row

	let { move, chosenMove, setChosenMove, tryWord } = $props();

	let notationMove = $state([]);
	class Blank {
		constructor(letter) {
			this.letter = letter;
			this.type = 'Blank';
		}
	}

	class NewLetter {
		constructor(letter) {
			this.letter = letter;
			this.type = 'NewLetter';
		}
	}

	class PlacedLetter {
		constructor(letter) {
			this.letter = letter;
			this.type = 'PlacedLetter';
		}
	}

	// convert the move to a notation move
	let nextUsed = $state(false);
	for (const letter of move.word.replaceAll(')', '')) {
		if (letter == '(') {
			nextUsed = true;
		} else if (letter == letter.toUpperCase()) {
			if (nextUsed) {
				notationMove.push(new PlacedLetter(letter));
			} else {
				notationMove.push(new NewLetter(letter));
			}

			nextUsed = false;
		} else if (letter == letter.toLowerCase()) {
			if (nextUsed) {
				notationMove.push(new PlacedLetter(letter));
			} else {
				notationMove.push(new Blank(letter));
			}

			nextUsed = false;
		}
	}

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
		{#each notationMove as letter}
			{#if letter instanceof NewLetter}
				<span class="letter-box user-added">{letter.letter}</span>
			{:else if letter instanceof PlacedLetter}
				<span class="letter-box already-on-board">{letter.letter.toUpperCase()}</span>
			{:else if letter instanceof Blank}
				<span class="letter-box blank user-added">{letter.letter}</span>
			{/if}
		{/each}
	</td>
	<td class="center-align">{move.score}</td>
	<td class="center-align"
		>{move.monte_carlo_value
			? move.value < 0
				? move.monte_carlo_value.toFixed(1) + ' AB'
				: move.monte_carlo_value.toFixed(1) + ' MC'
			: move.value.toFixed(1)}</td
	>
	<td class="center-align"
		>{Object.entries(move.rack_leave)
			.map(([letter, count]) => letter.repeat(count))
			.join('')}</td
	>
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
	.blank {
		color: var(--letter-green);
		position: relative;
		z-index: 1;
	}
	.blank::before {
		/* white circle in the middle*/
		content: '';
		display: block;
		width: 24px;
		height: 24px;
		border-radius: 50%;
		background-color: #fff;
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		z-index: -1;
	}

	.center-align {
		text-align: center;
	}

	.chosen-move {
		background-color: #4a90e2 !important;
		color: white !important;
	}
</style>
