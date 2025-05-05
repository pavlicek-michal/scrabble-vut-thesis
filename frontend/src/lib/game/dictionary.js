/*  
	@file src/lib/game/dictionary.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief File for dictionary functions such as checking if a word is valid or not.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

import {
	BOARD_SIZE,
	getDirectionCoordsAndSort,
	getTile,
	scrabbleBoard
} from '$lib/game/tilePlacement';

/**
 * Function to find what word was created out of tiles.
 * @param tiles tiles to find the word from
 * @returns {string} word created out of sorted tiles
 */
export function getWordFromTiles(tiles) {
	// find the direction of the word and sort the tiles by coordinates
	const { direction, sortedTiles } = getDirectionCoordsAndSort(tiles);
	if (!direction) return null;

	let start = sortedTiles[0].getPosition();
	let end = sortedTiles[sortedTiles.length - 1].getPosition();

	let word = '';
	if (direction === 'horizontal') {
		for (let i = start.col; i <= end.col; i++) {
			let tile = tiles.find((tile) => tile.getPosition().col === i);
			if (tile) {
				// 0 value means joker, lowercase specifies that it is joker
				if (tile.getValue() == 0) {
					word += tile.getLetter().toLowerCase();
				} else {
					word += tile.getLetter();
				}
			} else {
				// if tile is not in tiles, it means that it was not user-added
				// and needs to be filled with the corresponding letter from the board
				// that was already present
				word += getTile(start.row, i);
			}
		}
	} else {
		// same for vertical
		for (let i = start.row; i <= end.row; i++) {
			if (tiles.find((tile) => tile.getPosition().row === i)) {
				word += tiles.find((tile) => tile.getPosition().row === i).getLetter();
			} else {
				word += getTile(i, start.col);
			}
		}
	}

	return word;
}

/**
 * finds all words on the board that are created by the new tiles
 * and that need to be scored and checked for validity, even perpendicular ones
 * @param board
 * @param tileObjects
 * @param replaceJokerWithStar for some cases we want to replace joker with star
 * @returns {Array} array of found words and their details
 */
export function findAllWords(board, tileObjects, replaceJokerWithStar = false) {
	/* convert tileObjects to tiles, that are { row, col, letter } */
	const tiles = tileObjects.map((tile) => {
		const row = tile.getPosition().row;
		const col = tile.getPosition().col;
		const letter = tile.getLetter();
		const isJoker = tile.getValue() === 0;
		return { row, col, letter, isJoker };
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
		direction =
			(row > 0 && board[row - 1][col] !== 0) || (row < BOARD_SIZE - 1 && board[row + 1][col] !== 0)
				? 'vertical'
				: 'horizontal';
	} else {
		direction = tiles[0].col === tiles[1].col ? 'vertical' : 'horizontal';
	}

	let boardCopy = board.map((row) => [...row]);

	let jokers = [];
	for (let i = 0; i < tiles.length; i++) {
		const tile = tiles[i];
		const row = tile.row;
		const col = tile.col;
		const letter = tile.letter;
		boardCopy[row][col] = letter.toLowerCase();

		if (tile.isJoker) {
			jokers.push({ row, col });
		}
	}

	// boardCopy is same as board + the new word
	let words = [];
	let wordsCoords = [];

	let scrabbleNotation = {
		word: '',
		coords: {
			row: null,
			col: null
		},
		points: 0,
		direction: ''
	};
	if (direction == 'horizontal') {
		const originalStart = tiles[0].col;
		const originalEnd = tiles[tiles.length - 1].col;
		const row = tiles[0].row;
		let wordStart = originalStart;

		while (wordStart > 0 && boardCopy[row][wordStart - 1] !== 0) {
			wordStart--;
		}

		// wordStart must be converted to letter coordinate
		scrabbleNotation.coords.row = row;
		scrabbleNotation.coords.col = wordStart;
		scrabbleNotation.direction = 'horizontal';

		let horizontalWord = '';
		let horizontalWordCoords = [];
		let currCol = wordStart;
		while (currCol < BOARD_SIZE && boardCopy[row][currCol] !== 0) {
			if (replaceJokerWithStar && jokers.find((j) => j.row == row && j.col == currCol)) {
				horizontalWord += '*';
			} else {
				horizontalWord += boardCopy[row][currCol];
			}

			horizontalWordCoords.push({ row, col: currCol });

			if (board[row][currCol] !== 0) {
				scrabbleNotation.word += '(' + board[row][currCol].toLowerCase() + ')';
			} else {
				// check if joker
				if (jokers.find((j) => j.row == row && j.col == currCol)) {
					if (replaceJokerWithStar) {
						scrabbleNotation.word += '*';
					} else {
						scrabbleNotation.word += boardCopy[row][currCol].toLowerCase();
					}
				} else {
					scrabbleNotation.word += boardCopy[row][currCol].toUpperCase();
				}
			}

			currCol++;
		}
		// horizontal word is finished

		// find all vertical words the new word intersects with
		let verticalWords = [];
		let verticalWordsCoords = [];
		for (let tile of tiles) {
			let currRow = tile.row;
			let verticalWord = '';
			let verticalWordCoords = [];

			// look up
			while (currRow > 0 && boardCopy[currRow - 1][tile.col] !== 0) {
				currRow--;
			}

			// look down
			while (currRow < BOARD_SIZE && boardCopy[currRow][tile.col]) {
				if (replaceJokerWithStar && jokers.find((j) => j.row == currRow && j.col == tile.col)) {
					verticalWord += '*';
				} else {
					verticalWord += boardCopy[currRow][tile.col];
				}
				verticalWordCoords.push({ row: currRow, col: tile.col });
				currRow++;
			}
			if (verticalWord.length > 1) {
				verticalWords.push(verticalWord);
				verticalWordsCoords.push(verticalWordCoords);
			}
		}

		words = [horizontalWord, ...verticalWords];
		wordsCoords = [horizontalWordCoords, ...verticalWordsCoords];
	} else if (direction == 'vertical') {
		const originalStart = tiles[0].row;
		const originalEnd = tiles[tiles.length - 1].row;
		const col = tiles[0].col;
		let wordStart = originalStart;

		while (wordStart > 0 && boardCopy[wordStart - 1][col] !== 0) {
			wordStart--;
		}

		// wordStart must be converted to letter coordinate
		scrabbleNotation.coords.row = wordStart;
		scrabbleNotation.coords.col = col;
		scrabbleNotation.direction = 'vertical';

		let verticalWord = '';
		let verticalWordCoords = [];
		let currRow = wordStart;
		while (currRow < BOARD_SIZE && boardCopy[currRow][col] !== 0) {
			if (replaceJokerWithStar && jokers.find((j) => j.row == currRow && j.col == col)) {
				verticalWord += '*';
			} else {
				verticalWord += boardCopy[currRow][col];
			}
			verticalWordCoords.push({ row: currRow, col });

			if (board[currRow][col] !== 0) {
				scrabbleNotation.word += '(' + board[currRow][col].toLowerCase() + ')';
			} else {
				// check if joker
				if (jokers.find((j) => j.row == currRow && j.col == col)) {
					scrabbleNotation.word += boardCopy[currRow][col].toLowerCase();
				} else {
					scrabbleNotation.word += boardCopy[currRow][col].toUpperCase();
				}
			}

			currRow++;
		}

		let horizontalWords = [];
		let horizontalWordsCoords = [];
		for (let tile of tiles) {
			let currCol = tile.col;
			let horizontalWord = '';
			let horizontalWordCoords = [];

			while (currCol > 0 && boardCopy[tile.row][currCol - 1] !== 0) {
				currCol--;
			}

			while (currCol < BOARD_SIZE && boardCopy[tile.row][currCol]) {
				if (replaceJokerWithStar && jokers.find((j) => j.row == tile.row && j.col == currCol)) {
					horizontalWord += '*';
				} else {
					horizontalWord += boardCopy[tile.row][currCol];
				}
				horizontalWordCoords.push({ row: tile.row, col: currCol });
				currCol++;
			}
			if (horizontalWord.length > 1) {
				horizontalWords.push(horizontalWord);
				horizontalWordsCoords.push(horizontalWordCoords);
			}
		}

		words = [verticalWord, ...horizontalWords];
		wordsCoords = [verticalWordCoords, ...horizontalWordsCoords];
	}

	return { words, wordsCoords, scrabbleNotation };
}
