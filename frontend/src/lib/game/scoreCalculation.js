import { BOARD_SIZE, getTile, printBoard } from './tilePlacement';

export const LETTER_VALUES = {
	A: 1,
	B: 3,
	C: 2,
	D: 1,
	E: 1,
	F: 5,
	G: 5,
	H: 2,
	I: 1,
	J: 2,
	K: 1,
	L: 1,
	M: 2,
	N: 1,
	O: 1,
	P: 1,
	R: 1,
	S: 1,
	T: 1,
	U: 2,
	V: 1,
	X: 10,
	Y: 2,
	Z: 2,
	Á: 2,
	Č: 4,
	Ď: 8,
	É: 3,
	Ě: 3,
	Í: 2,
	Ň: 6,
	Ó: 7,
	Ř: 4,
	Š: 4,
	Ť: 7,
	Ů: 4,
	Ú: 5,
	Ý: 4,
	Ž: 4,
	'*': 0
};

export function findAllWords(board, tileObjects) {
	/* convert tileObjects to tiles, that are { row, col, letter } */
	const tiles = tileObjects.map((tile) => {
		const row = tile.getPosition().row;
		const col = tile.getPosition().col;
		const letter = tile.getLetter();
		return { row, col, letter };
	});

	// sort tiles
	tiles.sort((a, b) => {
		if (a.row === b.row) {
			return a.col - b.col;
		}
		return a.row - b.row;
	});

	let direction = null;
	if (tiles.length == 1) {
		const row = tiles[0].row;
		const col = tiles[0].col;
		direction = board[row - 1][col] !== 0 || board[row + 1][col] !== 0 ? 'vertical' : 'horizontal';
	} else {
		direction = tiles[0].col === tiles[1].col ? 'vertical' : 'horizontal';
	}

	let boardCopy = board.map((row) => [...row]);

	for (let i = 0; i < tiles.length; i++) {
		const tile = tiles[i];
		const row = tile.row;
		const col = tile.col;
		const letter = tile.letter;
		boardCopy[row][col] = letter;
	}

	// boardCopy is same as board + the new word
	let words = [];

	if (direction == 'horizontal') {
		const originalStart = tiles[0].col;
		const originalEnd = tiles[tiles.length - 1].col;
		const row = tiles[0].row;
		let wordStart = originalStart;

		while (boardCopy[row][wordStart - 1] !== 0) {
			wordStart--;
		}

		let horizontalWord = '';
		let currCol = wordStart;
		while (boardCopy[row][currCol] !== 0) {
			horizontalWord += boardCopy[row][currCol];
			currCol++;
		}
		// horizontal word is finished

		// find all vertical words the new word intersects with
		let verticalWords = [];
		for (let tile of tiles) {
			let currRow = tile.row;
			let verticalWord = '';

			// look up
			while (currRow - 1 >= 0 && boardCopy[currRow - 1][tile.col] !== 0) {
				currRow--;
			}

			// look down
			while (currRow < BOARD_SIZE && boardCopy[currRow][tile.col]) {
				verticalWord += boardCopy[currRow][tile.col];
				currRow++;
			}
			if (verticalWord.length > 1) {
				verticalWords.push(verticalWord);
			}
		}

		words = [horizontalWord, ...verticalWords];
	} else if (direction == 'vertical') {
		const originalStart = tiles[0].row;
		const originalEnd = tiles[tiles.length - 1].row;
		const col = tiles[0].col;
		let wordStart = originalStart;

		while (boardCopy[wordStart - 1][col] !== 0) {
			wordStart--;
		}

		let verticalWord = '';
		let currRow = wordStart;
		while (boardCopy[currRow][col] !== 0) {
			verticalWord += boardCopy[currRow][col];
			currRow++;
		}

		let horizontalWords = [];
		for (let tile of tiles) {
			let currCol = tile.col;
			let horizontalWord = '';

			while (currCol - 1 >= 0 && boardCopy[tile.row][currCol - 1] !== 0) {
				currCol--;
			}

			while (currCol < BOARD_SIZE && boardCopy[tile.row][currCol]) {
				horizontalWord += boardCopy[tile.row][currCol];
				currCol++;
			}
			if (horizontalWord.length > 1) {
				horizontalWords.push(horizontalWord);
			}
		}

		words = [verticalWord, ...horizontalWords];
	}

	console.log('Words found:', words);
	return words;
}
