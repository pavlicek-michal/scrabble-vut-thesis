<script>
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';

	const word2xTiles = [
		[1, 1],
		[2, 2],
		[3, 3],
		[4, 4],
		[1, 13],
		[2, 12],
		[3, 11],
		[4, 10],
		[13, 1],
		[12, 2],
		[11, 3],
		[10, 4],
		[13, 13],
		[12, 12],
		[11, 11],
		[10, 10]
	];
	const word3xTiles = [
		[0, 0],
		[0, 7],
		[0, 14],
		[7, 0],
		[7, 14],
		[14, 0],
		[14, 7],
		[14, 14]
	];
	const letter2xTiles = [
		[6, 2],
		[8, 2],
		[2, 6],
		[6, 6],
		[8, 6],
		[12, 6],
		[2, 8],
		[6, 8],
		[8, 8],
		[12, 8],
		[6, 12],
		[8, 12],
		[0, 3],
		[0, 11],
		[3, 0],
		[3, 14],
		[11, 0],
		[11, 14],
		[14, 3],
		[14, 11],
		[3, 7],
		[11, 7],
		[7, 3],
		[7, 11]
	];
	const letter3xTiles = [
		[5, 1],
		[9, 1],
		[1, 5],
		[5, 5],
		[9, 5],
		[13, 5],
		[1, 9],
		[5, 9],
		[9, 9],
		[13, 9],
		[5, 13],
		[9, 13]
	];

	var gameboard = [];
	for (let x = 0; x < 15; x++) {
		gameboard[x] = [];
		for (let y = 0; y < 15; y++) {
			gameboard[x][y] = {
				letterDOM: null
			};
		}
	}
</script>

<div id="gameboard-wrapper">
	<div id="gameboard">
		<div id="coords-letter">
			<div>A</div>
			<div>B</div>
			<div>C</div>
			<div>D</div>
			<div>E</div>
			<div>F</div>
			<div>G</div>
			<div>H</div>
			<div>I</div>
			<div>J</div>
			<div>K</div>
			<div>L</div>
			<div>M</div>
			<div>N</div>
			<div>O</div>
		</div>
		<div id="coords-number">
			<div>1</div>
			<div>2</div>
			<div>3</div>
			<div>4</div>
			<div>5</div>
			<div>6</div>
			<div>7</div>
			<div>8</div>
			<div>9</div>
			<div>10</div>
			<div>11</div>
			<div>12</div>
			<div>13</div>
			<div>14</div>
			<div>15</div>
		</div>
		{#each Array.from({ length: 15 }, (_, x) => x) as x}
			{#each Array.from({ length: 15 }, (_, y) => y) as y}
				<div
					id={`x-${x}:y-${y}`}
					class={'tile' +
						(x === 7 && y === 7 ? ' center-tile' : '') +
						(word2xTiles.some(([a, b]) => a === x && b === y) ? ' s2' : '') +
						(word3xTiles.some(([a, b]) => a === x && b === y) ? ' s3' : '') +
						(letter2xTiles.some(([a, b]) => a === x && b === y) ? ' p2' : '') +
						(letter3xTiles.some(([a, b]) => a === x && b === y) ? ' p3' : '') +
						(draggingStore.dragging ? ' hover' : '')}
					bind:this={gameboard[x][y].letterDOM}
					onmouseover={() => {
						draggingStore.hoveredTile = gameboard[x][y];
					}}
					onmouseout={() => {
						draggingStore.hoveredTile = null;
					}}
					onfocus={() => {
						draggingStore.hoveredTile = gameboard[x][y];
					}}
					onblur={() => {
						draggingStore.hoveredTile = null;
					}}
					aria-grabbed={draggingStore.dragging}
					role="button"
					tabindex="0"
				></div>
			{/each}
		{/each}
	</div>
</div>

<style>
	#gameboard-wrapper {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 30px;

		padding-bottom: 20px;
	}
	#gameboard {
		display: grid;

		/* 18x18 */
		grid-template-columns: repeat(15, 1fr);

		justify-content: center;
		align-content: center;

		width: fit-content;

		position: relative;
		z-index: 1;
	}

	/* TILE DESIGN */
	.hover:hover {
		transition: background-color 0.2s ease;
		background-color: #c7a346;
	}
	.tile {
		background-color: var(--primary);

		border-radius: var(--border-radius);

		width: var(--letter-size);
		height: var(--letter-size);

		position: relative;

		border-right: 2px solid var(--bg-color);
		border-left: 1px solid var(--bg-color);
		border-top: 1px solid var(--bg-color);
		border-bottom: 2px solid var(--bg-color);
	}
	.tile::after {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);

		font-size: 1.5rem;
		font-weight: bold;

		font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
	}
	/* star inside */
	.center-tile {
		background-color: var(--p3) !important;
	}
	.center-tile::after {
		content: '🌟';
	}

	.s2 {
		background-color: var(--s2);
	}
	.s2::after {
		content: '2s';
		color: var(--s2-text);
	}
	.s3 {
		background-color: var(--s3);
	}
	.s3::after {
		content: '3s';
		color: var(--s3-text);
	}

	.p2 {
		background-color: var(--p2);
	}
	.p2::after {
		content: '2p';
		color: var(--p2-text);
	}

	.p3 {
		background-color: var(--p3); /*salmon*/
	}
	.p3::after {
		content: '3p';
		color: var(--p3-text);
	}

	#coords-letter,
	#coords-number {
		position: absolute;
		display: flex;
		align-items: center;
		justify-content: center;

		text-align: center;

		color: var(--letter-dark-green);
		font-weight: bold;
		font-size: 0.8rem;
		opacity: 0.35;

		gap: 3px;
	}
	#coords-letter div {
		width: var(--letter-size);
	}
	#coords-letter {
		bottom: calc(100% + 2px);
	}
	#coords-number {
		right: calc(100% + 2px);
		flex-direction: column;
	}
	#coords-number div {
		height: var(--letter-size);
		line-height: var(--letter-size);
	}

	.letter {
		height: var(--letter-size);
		width: var(--letter-size);

		box-sizing: border-box;

		background-color: var(--letter-green);

		border: 1px solid var(--letter-dark-green);

		border-bottom: 5px solid var(--letter-dark-green);
		border-radius: var(--border-radius);

		display: flex;
		justify-content: center;
		align-items: center;

		color: white;
		font-size: 1.5rem;
		font-weight: bold;

		user-select: none;

		position: static;
	}
	.letter::after {
		content: '';
	}

	#player-section {
		width: 100%;

		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	#player-letters {
		display: flex;
		justify-content: space-around;
		align-items: center;

		max-width: calc((var(--letter-size) * 15) + var(--tile-gap) * 14);
		width: 100%;
		box-sizing: border-box;
		border-radius: var(--border-radius);

		position: relative;

		user-select: none;
		z-index: 20;

		background-color: var(--brownish);

		padding: 10px;
	}
</style>
