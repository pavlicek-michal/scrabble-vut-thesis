/*  
	@file src/lib/game/tile.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Tile class for representing a tile in the game.
	@details This class represents a tile in the game, including its letter, value, and position on the board or in the rack.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

/**
 * Tile class for internal representation of a tile in the game.
 */
export class Tile {
	static idCounter = 0;
	static IN_RACK = 0;
	static ON_BOARD = 1;
	static PLACED = 2;

	constructor(letter, value, row = null, col = null) {
		this.id = Tile.idCounter++;
		this.letter = letter;
		this.value = value;
		this.row = row;
		this.col = col;
		// status of the tile: 0 - in rack, 1 - on board, 2 - placed
		this.status = Tile.IN_RACK;
		this.justPlaced = false;
		this.isJoker = false;
	}

	place() {
		this.status = Tile.PLACED;
	}
	putOnBoard(row, col) {
		this.row = row;
		this.col = col;
		this.status = Tile.ON_BOARD;
	}
	putInRack() {
		this.row = null;
		this.col = null;
		this.status = Tile.IN_RACK;
	}

	isInRack() {
		return this.status === Tile.IN_RACK;
	}
	isOnBoard() {
		return this.status === Tile.ON_BOARD;
	}
	isPlaced() {
		return this.status === Tile.PLACED;
	}

	getPosition() {
		return { row: this.row, col: this.col };
	}
	getLetter() {
		return this.letter;
	}
	getValue() {
		return this.value;
	}
}

/**
 * If you said new Tile in some files, Svelte would take it as a component.
 * So we need to create a function that creates a tile.
 * @param letter
 * @param value
 * @param row
 * @param col
 * @returns {Tile}
 */
export function createTile(letter, value, row = null, col = null) {
	return new Tile(letter, value, row, col);
}
