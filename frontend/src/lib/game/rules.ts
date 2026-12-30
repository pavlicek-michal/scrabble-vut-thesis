// Rules needed to help the player while they are laying a word. The backend has the final say
// (backend/src/game.rs), including the dictionary.

import type { Direction, Move, PlacedTile } from '../types.ts';

export const BOARD_SIZE = 15;
export const RACK_SIZE = 7;
const CENTER = 7;
const BINGO_BONUS = 50;

// prettier-ignore
export const LETTER_VALUES: Record<string, number> = {
	A: 1, Á: 2, B: 3, C: 2, Č: 4, D: 1, Ď: 8, E: 1, É: 3, Ě: 3, F: 5, G: 5, H: 2, I: 1, Í: 2,
	J: 2, K: 1, L: 1, M: 2, N: 1, Ň: 6, O: 1, Ó: 7, P: 1, R: 1, Ř: 4, S: 1, Š: 4, T: 1, Ť: 7,
	U: 2, Ú: 5, Ů: 4, V: 1, X: 10, Y: 2, Ý: 4, Z: 2, Ž: 4
};

export type Premium = 'double-word' | 'triple-word' | 'double-letter' | 'triple-letter';

// one quarter of the board, the rest is symmetrical
const QUARTER = [
	'W..d...W',
	'.w...t..',
	'..w...d.',
	'd..w...d',
	'....w...',
	'.t...t..',
	'..d...d.',
	'W..d...w'
];
const PREMIUMS: Record<string, Premium> = {
	w: 'double-word',
	W: 'triple-word',
	d: 'double-letter',
	t: 'triple-letter'
};

export function premiumAt(row: number, col: number): Premium | undefined {
	const mirror = (i: number) => Math.min(i, BOARD_SIZE - 1 - i);
	return PREMIUMS[QUARTER[mirror(row)]?.[mirror(col)] ?? ''];
}

/** Placed tiles by `key(row, col)`. */
export type Board = ReadonlyMap<number, PlacedTile>;

export function key(row: number, col: number): number {
	return row * BOARD_SIZE + col;
}

export function boardAfter(moves: Move[]): Board {
	const tiles = moves.flatMap((move) => (move.type === 'play' ? move.tiles : []));
	return new Map(tiles.map((tile) => [key(tile.row, tile.col), tile]));
}

/** What the laid tiles make. */
export type Attempt = { points: number; words: PlacedTile[][] };

/** Null if the tiles can't be played like this. The words still may not exist. */
export function tryOut(board: Board, tiles: PlacedTile[]): Attempt | null {
	const first = tiles[0];
	if (!first || tiles.some((tile) => board.has(key(tile.row, tile.col)))) return null;

	const after = new Map([
		...board,
		...tiles.map((tile) => [key(tile.row, tile.col), tile] as const)
	]);
	const sameRow = tiles.every((tile) => tile.row === first.row);
	const sameCol = tiles.every((tile) => tile.col === first.col);
	if (!sameRow && !sameCol) return null;

	const direction: Direction = sameRow ? 'horizontal' : 'vertical';
	const main = wordThrough(after, first, direction);
	if (!tiles.every((tile) => main.includes(tile))) return null; // there is a gap

	const across = sameRow ? 'vertical' : 'horizontal';
	const crosses = tiles
		.map((tile) => wordThrough(after, tile, across))
		.filter((word) => word.length > 1);

	if (board.size === 0) {
		if (tiles.length < 2 || !after.has(key(CENTER, CENTER))) return null;
	} else if (main.length === tiles.length && crosses.length === 0) {
		return null; // doesn't touch anything
	}

	// a single tile may make only a word in the other direction
	const words = [main, ...crosses].filter((word) => word.length > 1);
	const points = words.reduce((sum, word) => sum + wordScore(board, word), 0);
	return { points: points + (tiles.length === RACK_SIZE ? BINGO_BONUS : 0), words };
}

export const wordText = (word: PlacedTile[]) => word.map((tile) => tile.letter).join('');

function wordThrough(board: Board, tile: PlacedTile, direction: Direction): PlacedTile[] {
	const [down, right] = direction === 'vertical' ? [1, 0] : [0, 1];
	const at = (offset: number) => {
		const row = tile.row + down * offset;
		const col = tile.col + right * offset;
		const inside = row >= 0 && col >= 0 && row < BOARD_SIZE && col < BOARD_SIZE;
		return inside ? board.get(key(row, col)) : undefined;
	};
	let start = 0;
	while (at(start - 1)) start--;
	const word: PlacedTile[] = [];
	for (let next = at(start); next; next = at(++start)) word.push(next);
	return word;
}

function wordScore(before: Board, word: PlacedTile[]): number {
	let score = 0;
	let multiplier = 1;
	for (const tile of word) {
		const value = tile.joker ? 0 : (LETTER_VALUES[tile.letter] ?? 0);
		// bonus squares count only for the newly laid letters
		const isNew = !before.has(key(tile.row, tile.col));
		const premium = isNew ? premiumAt(tile.row, tile.col) : undefined;
		if (premium === 'double-word') multiplier *= 2;
		if (premium === 'triple-word') multiplier *= 3;
		score += value * (premium === 'double-letter' ? 2 : premium === 'triple-letter' ? 3 : 1);
	}
	return score * multiplier;
}

/** "8G" is horizontal, "G8" vertical. */
export function coordinates(play: { row: number; col: number; direction: Direction }): string {
	const row = play.row + 1;
	const col = String.fromCharCode(65 + play.col);
	return play.direction === 'horizontal' ? `${row}${col}` : `${col}${row}`;
}
