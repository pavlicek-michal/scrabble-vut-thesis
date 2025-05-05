/*  
	@file src/lib/game/tilePlacement.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Tile placement and scoring functions for the game.
	@details This file contains functions for placing tiles on the board, checking if the placement is valid,
			 and calculating scores for the played words.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

import { getWordFromTiles } from '$lib/game/dictionary';
import { showToast } from '$lib/stores/toast.svelte';
import { findAllWords } from './dictionary';
import { calculateScore } from './scoreCalculation';

export const BOARD_SIZE = 15;

export var scrabbleBoard;
export var jokers = [];
createBoard();

// create a 15x15 board filled with 0s
export function createBoard() {
	scrabbleBoard = Array(BOARD_SIZE)
		.fill()
		.map(() => Array(BOARD_SIZE).fill(0));
}
// get the tile at the given position
export function getTile(row, col) {
	return scrabbleBoard[row][col];
}
// set the tile at the given position
export function setTile(row, col, value) {
	if (row >= BOARD_SIZE || col >= BOARD_SIZE) return false;
	if (row < 0 || col < 0) return false;

	scrabbleBoard[row][col] = value;
	return true;
}

/**
 * places the word on the board at the given position
 * correctly checks if the word can be placed there
 * @param word
 * @param row
 * @param col
 * @param isVertical
 */
function placeWord(word, row, col, isVertical) {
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

/**
 * checks that the tiles are not placed on existing tiles on the board
 * @param tiles
 * @returns {boolean} true if the board is empty, false otherwise
 */
function checkIfBoardEmpty(tiles) {
	for (let i = 0; i < tiles.length; i++) {
		const row = tiles[i].getPosition().row;
		const col = tiles[i].getPosition().col;

		if (scrabbleBoard[row][col] !== 0) {
			return false;
		}
	}

	return true;
}

/**
 * checks that newly placed tiles are aligned in one row or column
 * @param {*} tiles
 * @returns {boolean} true if the tiles are aligned, false otherwise
 */
function areTilesAligned(tiles) {
	if (tiles.length <= 1) return true;

	const rows = tiles.map((tile) => tile.getPosition().row);
	const cols = tiles.map((tile) => tile.getPosition().col);

	const rowsAreEqual = rows.every((row) => row === rows[0]);
	const colsAreEqual = cols.every((col) => col === cols[0]);

	return rowsAreEqual || colsAreEqual;
}

/**
 * gets direction of the tiles and sorts them
 * @param {*} tiles
 * @returns {{ direction: string | null, sortedTiles: Tile[] | null, coords: { row: number, col: number } }}
 */
export function getDirectionCoordsAndSort(tiles) {
	if (!areTilesAligned(tiles)) return { direction: null, sortedTiles: null };

	const isHorizontal = tiles.every((tile) => tile.getPosition().row === tiles[0].getPosition().row);
	const sortedTiles = [...tiles].sort((a, b) =>
		isHorizontal
			? a.getPosition().col - b.getPosition().col
			: a.getPosition().row - b.getPosition().row
	);

	return {
		direction: isHorizontal ? 'horizontal' : 'vertical',
		sortedTiles,
		coords: sortedTiles[0].getPosition()
	};
}

/**
 * Checks that there is not a space between the tiles
 * @param {*} tiles
 * @returns {boolean} true if the tiles are continuous, false otherwise
 */
function areTilesContinuous(tiles) {
	if (tiles.length === 0) return false;

	// get sorted array of tiles
	const { direction, sortedTiles } = getDirectionCoordsAndSort(tiles);
	if (!direction) return false;

	// check if new tiles + already placed tiles form a continuous line
	mainloop: for (
		let i =
			direction == 'horizontal'
				? sortedTiles[0].getPosition().col
				: sortedTiles[0].getPosition().row;
		i <=
		(direction == 'horizontal'
			? sortedTiles[sortedTiles.length - 1].getPosition().col
			: sortedTiles[sortedTiles.length - 1].getPosition().row);
		i++
	) {
		if (direction == 'horizontal') {
			// means there is not yet a letter placed on this tile => must be one of played tiles
			if (!scrabbleBoard[sortedTiles[0].getPosition().row][i]) {
				// one of sortedTiles must have these coords
				for (let j = 0; j < sortedTiles.length; j++) {
					if (sortedTiles[j].getPosition().col == i) {
						continue mainloop;
					}
				}
				return false;
			}
		} else {
			// means there is not yet a letter placed on this tile => must be one of played tiles
			if (!scrabbleBoard[i][sortedTiles[0].getPosition().col]) {
				// one of sortedTiles must have these coords
				for (let j = 0; j < sortedTiles.length; j++) {
					if (sortedTiles[j].getPosition().row == i) {
						continue mainloop;
					}
				}
				return false;
			}
		}
	}

	return true;
}

/**
 * Checks that placed tiles are connected to already placed tiles on the board
 * (rule in Scrabble)
 * @param {*} tiles
 * @returns {boolean} true if the tiles are connected, false otherwise
 */
function doTilesConnect(tiles) {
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
		return (
			tiles.length > 1 &&
			tiles.some((tile) => tile.getPosition().row === 7 && tile.getPosition().col === 7)
		);
	}

	const connects = tiles.some((tile) => {
		const row = tile.getPosition().row;
		const col = tile.getPosition().col;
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

/**
 * Uses the above functions to check if the placement of tiles is valid.
 * @param {*} tiles
 * @returns {boolean} true if the placement is valid, false otherwise
 */
export function isPlacementValid(tiles) {
	if (tiles.length === 0) return false;

	const { direction, sortedTiles, coords } = getDirectionCoordsAndSort(tiles);

	const word = getWordFromTiles(tiles);
	if (!word) return false;

	const empty = checkIfBoardEmpty(tiles);
	const aligned = areTilesAligned(tiles);
	const continuous = areTilesContinuous(sortedTiles);
	const connects = doTilesConnect(tiles);

	return empty && aligned && continuous && connects;
}

/**
 * Play a move from tiles + check if the words are valid
 * @param {*} tiles
 * @param {*} checkWordsValidity
 */
export async function playTiles(tiles, checkWordsValidity) {
	let playedTiles = []; // holds position and letter
	// finds played tiles and joker positions
	for (let i = 0; i < tiles.length; i++) {
		playedTiles.push({
			position: tiles[i].getPosition(),
			letter: tiles[i].getLetter(),
			isJoker: tiles[i].value == 0
		});

		if (tiles[i].value == 0) {
			jokers.push(tiles[i].getPosition());
		}
	}

	// check if the tiles are placed correctly
	// e.g., if they are aligned, continuous, etc.
	if (!isPlacementValid(tiles)) {
		return false;
	}

	// find all words the newly placed tiles form
	// check if the words are in the dictionary
	let { words, wordsCoords, scrabbleNotation } = findAllWords(scrabbleBoard, tiles);
	let findAllWithJokers = findAllWords(scrabbleBoard, tiles, true);
	/* for (let word of words) {
		if (!isWordInDict(word.toUpperCase(), dictionary)) {
			showToast(`Slovo "${word.toUpperCase()}" není ve slovníku.`, {
				type: 'error',
				duration: 5000
			});
			return false;
		}
	} */
	let areWordsValid = await checkWordsValidity(words);
	console.log('areWordsValid', areWordsValid);
	if (!areWordsValid) {
		return false;
	}

	// place the word on the board
	const { direction, sortedTiles, coords } = getDirectionCoordsAndSort(tiles);
	const word = getWordFromTiles(tiles);
	const points = calculateScore(findAllWithJokers.wordsCoords, findAllWithJokers.words);
	placeWord(word, coords.row, coords.col, direction == 'vertical');

	if (tiles.length === 7) {
		points += 50; // bonus for using all tiles
	}

	scrabbleNotation.points = points;
	// return score for the words played
	return {
		words: words,
		points: points,
		playedTiles: playedTiles,
		scrabbleNotation: scrabbleNotation
	};
}
