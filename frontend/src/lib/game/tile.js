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

export function createTile(letter, value, row = null, col = null) {
	return new Tile(letter, value, row, col);
}
