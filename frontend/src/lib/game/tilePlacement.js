import { getWordFromTiles } from '$lib/game/dictionary';

const BOARD_SIZE = 15;

var scrabbleBoard;
createBoard();

export function createBoard() {
	scrabbleBoard = Array(BOARD_SIZE)
		.fill()
		.map(() => Array(BOARD_SIZE).fill(0));
}
export function getTile(row, col) {
	return scrabbleBoard[row][col];
}
export function setTile(row, col, value) {
	if (row >= BOARD_SIZE || col >= BOARD_SIZE) return false;
	if (row < 0 || col < 0) return false;

	scrabbleBoard[row][col] = value;
	return true;
}

export function placeWord(word, row, col, isVertical) {
	for (let i = 0; i < word.length; i++) {
		const targetRow = isVertical ? row + i : row;
		const targetCol = isVertical ? col : col + i;

		// check if targetRow and targetCol are within the board
		if (targetRow >= BOARD_SIZE || targetCol >= BOARD_SIZE) return false;
		// check that if the target cell is not empty it does not have a different letter
		if (scrabbleBoard[targetRow][targetCol] && scrabbleBoard[targetRow][targetCol] !== word[i]) {
			return false;
		}
		setTile(targetRow, targetCol, word[i]);
	}

	return true;
}

function checkIfBoardEmpty(word, row, col, isVertical) {
	for (let i = 0; i < word.length; i++) {
		const r = isVertical ? row + i : row;
		const c = isVertical ? col : col + i;
		if (getTile(r, c)) {
			return false;
		}
	}
	return true;
}

function areTilesAligned(tiles) {
	if (tiles.length <= 1) return true;

	console.log(tiles);
	const rows = tiles.map((tile) => tile.coords[0]);
	const cols = tiles.map((tile) => tile.coords[1]);

	const rowsAreEqual = rows.every((row) => row === rows[0]);
	const colsAreEqual = cols.every((col) => col === cols[0]);

	return rowsAreEqual || colsAreEqual;
}

export function getDirectionCoordsAndSort(tiles) {
	if (!areTilesAligned(tiles)) return { direction: null, sortedTiles: null };

	const isHorizontal = tiles.every((tile) => tile.coords[0] === tiles[0].coords[0]);
	const sortedTiles = [...tiles].sort((a, b) =>
		isHorizontal ? a.coords[1] - b.coords[1] : a.coords[0] - b.coords[0]
	);

	return {
		direction: isHorizontal ? 'horizontal' : 'vertical',
		sortedTiles,
		coords: tiles[0].coords
	};
}

// checks if only one word is formed in the played direction
export function areTilesContinuous(tiles) {
	if (tiles.length === 0) return false;

	// get sorted array of tiles
	const { direction, sortedTiles } = getDirectionCoordsAndSort(tiles);
	if (!direction) return false;

	// check if new tiles + already placed tiles form a continuous line
	mainloop: for (
		let i = direction == 'horizontal' ? sortedTiles[0].coords[1] : sortedTiles[0].coords[0];
		i <=
		(direction == 'horizontal'
			? sortedTiles[sortedTiles.length - 1].coords[1]
			: sortedTiles[sortedTiles.length - 1].coords[0]);
		i++
	) {
		if (direction == 'horizontal') {
			// means there is not yet a letter placed on this tile => must be one of played tiles
			if (!scrabbleBoard[sortedTiles[0].coords[0]][i]) {
				// one of sortedTiles must have these coords
				for (let j = 0; j < sortedTiles.length; j++) {
					if (sortedTiles[j].coords[1] == i) {
						continue mainloop;
					}
				}
				return false;
			}
		} else {
			// means there is not yet a letter placed on this tile => must be one of played tiles
			if (!scrabbleBoard[i][sortedTiles[0].coords[1]]) {
				// one of sortedTiles must have these coords
				for (let j = 0; j < sortedTiles.length; j++) {
					if (sortedTiles[j].coords[0] == i) {
						continue mainloop;
					}
				}
				return false;
			}
		}
	}

	return true;
}

export function doTilesConnect(tiles) {
	// in first move, check if [7, 7] is occupied, else nothing
	// check if board is empty
	let boardEmpty = true;
	for (let i = 0; i < BOARD_SIZE; i++) {
		for (let j = 0; j < BOARD_SIZE; j++) {
			if (scrabbleBoard[i][j] !== 0) {
				boardEmpty = false;
				break;
			}
		}
	}

	if (boardEmpty) {
		return tiles.some((tile) => tile.coords[0] === 7 && tile.coords[1] === 7);
	}

	console.log(scrabbleBoard);

	const connects = tiles.some((tile) => {
		const [row, col] = tile.coords;
		// Check adjacent cells (up, down, left, right)
		return (
			(row > 0 && scrabbleBoard[row - 1][col] !== 0) || // Up
			(row < BOARD_SIZE - 1 && scrabbleBoard[row + 1][col] !== 0) || // Down
			(col > 0 && scrabbleBoard[row][col - 1] !== 0) || // Left
			(col < BOARD_SIZE - 1 && scrabbleBoard[row][col + 1] !== 0) // Right
		);
	});

	return connects;
}

export function isPlacementValid(tiles) {
	if (tiles.length === 0) return false;

	const { direction, sortedTiles, coords } = getDirectionCoordsAndSort(tiles);

	const word = getWordFromTiles(tiles);
	console.log('word', word);
	if (!word) return false;

	const empty = checkIfBoardEmpty(word, coords[0], coords[1], direction);
	const aligned = areTilesAligned(tiles);
	const continuous = areTilesContinuous(sortedTiles);
	const connects = doTilesConnect(tiles);

	console.log(empty, aligned, continuous, connects);
	if (!empty || !aligned || !continuous || !connects) return false;

	placeWord(word, coords[0], coords[1], direction == 'vertical');

	return true;
}
