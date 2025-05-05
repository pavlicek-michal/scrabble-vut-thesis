/*  
	@file src/lib/game/scoreCalculation.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief File for calculating score of played tiles and checking if the placement is valid.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

import { findAllWords } from './dictionary';
import { BOARD_SIZE, isPlacementValid, jokers, scrabbleBoard } from './tilePlacement';

// values of letters in Czech Scrabble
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

// position of multipliers on the board
export const MULTIPLIER_POSITIONS = {
	doubleWord: [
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
		[10, 10],
		[7, 7]
	],
	tripleWord: [
		[0, 0],
		[0, 7],
		[0, 14],
		[7, 0],
		[7, 14],
		[14, 0],
		[14, 7],
		[14, 14]
	],
	doubleLetter: [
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
	],
	tripleLetter: [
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
	]
};

function isLowerCase(str) {
	return str === str.toLowerCase() && str !== str.toUpperCase();
}

// Find if playedTiles is on top of some multiplier
// Add all words' letters together
// essentially the same function as in Rust implementation
export function calculateScore(wordsCoords, words) {
	let totalScore = 0;

	for (let i = 0; i < words.length; i++) {
		let wordMultiplier = 1;
		const word = words[i];
		const coords = wordsCoords[i];
		let wordScore = 0;

		for (let j = 0; j < word.length; j++) {
			const letter = word[j];
			const row = coords[j].row;
			const col = coords[j].col;

			let letterScore = letter == '*' ? 0 : LETTER_VALUES[letter.toUpperCase()];
			// if row, col is in jokers
			if (jokers.some((joker) => joker.row === row && joker.col === col)) {
				letterScore = 0;
			}

			// check if is lowercase and is not already on board
			if (isLowerCase(letter) && scrabbleBoard[row][col] == 0) {
				if (MULTIPLIER_POSITIONS.doubleLetter.some(([r, c]) => r === row && c === col)) {
					wordScore += letterScore;
				} else if (MULTIPLIER_POSITIONS.tripleLetter.some(([r, c]) => r === row && c === col)) {
					wordScore += letterScore * 2;
				} else if (MULTIPLIER_POSITIONS.doubleWord.some(([r, c]) => r === row && c === col)) {
					wordMultiplier *= 2;
				} else if (MULTIPLIER_POSITIONS.tripleWord.some(([r, c]) => r === row && c === col)) {
					wordMultiplier *= 3;
				}
			} else if (letter == '*') {
				if (MULTIPLIER_POSITIONS.doubleWord.some(([r, c]) => r === row && c === col)) {
					wordMultiplier *= 2;
				} else if (MULTIPLIER_POSITIONS.tripleWord.some(([r, c]) => r === row && c === col)) {
					wordMultiplier *= 3;
				}
			}

			wordScore += letterScore;
		}

		totalScore += wordScore * wordMultiplier;
	}

	return totalScore;
}

/**
 * Calculates the score for a play of tiles on the board. Uses all the above functions.
 * @param {Array} tiles - Array of tile objects representing the played tiles.
 * @returns {number} - The total score for the play.
 */
export function getScoreForPlay(tiles) {
	if (tiles.length === 0) return 0;

	if (!isPlacementValid(tiles)) {
		return 0;
	}

	let { words, wordsCoords } = findAllWords(scrabbleBoard, tiles, true);
	let score = calculateScore(wordsCoords, words);

	if (tiles.length == 7) {
		score += 50; // bonus for using all tiles
	}

	return score;
}
