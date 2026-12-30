import { describe, expect, it } from 'vitest';
import type { Direction, PlacedTile } from '../types.ts';
import { boardAfter, coordinates, key, premiumAt, previewScore, type Board } from './rules.ts';

const EMPTY: Board = new Map();

/** '.' skips a square, a lowercase letter is a joker. */
function lay(word: string, row: number, col: number, direction: Direction = 'horizontal') {
	return [...word].flatMap((letter, i): PlacedTile[] =>
		letter === '.'
			? []
			: [
					{
						row: direction === 'vertical' ? row + i : row,
						col: direction === 'horizontal' ? col + i : col,
						letter: letter.toUpperCase(),
						joker: letter !== letter.toUpperCase()
					}
				]
	);
}

function board(...tiles: PlacedTile[]): Board {
	return new Map(tiles.map((tile) => [key(tile.row, tile.col), tile]));
}

describe('premiumAt', () => {
	it('has the right number of bonus squares', () => {
		const counts: Record<string, number> = {};
		for (let row = 0; row < 15; row++) {
			for (let col = 0; col < 15; col++) {
				const premium = premiumAt(row, col) ?? 'none';
				counts[premium] = (counts[premium] ?? 0) + 1;
			}
		}
		expect(counts).toEqual({
			'triple-word': 8,
			'double-word': 17,
			'triple-letter': 12,
			'double-letter': 24,
			none: 164
		});
	});
});

describe('previewScore', () => {
	it('scores the first word', () => {
		expect(previewScore(EMPTY, lay('PITÉ', 7, 6))).toBe(12);
		expect(previewScore(EMPTY, lay('PITé', 7, 6))).toBe(6);
		expect(previewScore(EMPTY, lay('PITÉ', 6, 7, 'vertical'))).toBe(12);
	});

	it('adds a bonus for all seven letters', () => {
		expect(previewScore(EMPTY, lay('AAAAAAA', 7, 4))).toBe(64);
	});

	it('requires the first word to cross the centre', () => {
		expect(previewScore(EMPTY, lay('PITÉ', 0, 0))).toBeNull();
		expect(previewScore(EMPTY, lay('A', 7, 7))).toBeNull();
	});

	const pite = board(...lay('PITÉ', 7, 6));

	it('counts every new word', () => {
		// SA = 1 + 1*2, PA = 1 + 1*2
		expect(previewScore(pite, lay('SA', 8, 5))).toBe(6);
	});

	it('counts a word extended by one letter only once', () => {
		expect(previewScore(pite, lay('S', 7, 5))).toBe(7);
		expect(previewScore(pite, lay('S', 6, 7))).toBe(2);
	});

	it('does not use bonuses under older letters again', () => {
		expect(previewScore(pite, lay('S.A', 6, 7, 'vertical'))).toBe(3);
	});

	it('refuses illegal placements', () => {
		expect(previewScore(pite, [])).toBeNull();
		expect(previewScore(pite, lay('AA', 0, 0))).toBeNull(); // alone
		expect(previewScore(pite, lay('AA', 7, 9))).toBeNull(); // on another letter
		expect(previewScore(pite, lay('A.A', 8, 6))).toBeNull(); // gap
		expect(previewScore(pite, [...lay('A', 8, 6), ...lay('A', 9, 7)])).toBeNull(); // diagonal
	});

	it('does not join opposite edges of the board', () => {
		const edge = board(...lay('AA', 5, 13));
		expect(previewScore(edge, lay('AA', 6, 0))).toBeNull();
	});
});

it('boardAfter puts the tiles of all moves together', () => {
	const tiles = lay('PITÉ', 7, 6);
	const result = boardAfter([
		{ mine: true, rack: null, type: 'pass' },
		{
			mine: false,
			rack: null,
			type: 'play',
			word: 'PITÉ',
			row: 7,
			col: 6,
			direction: 'horizontal',
			points: 12,
			tiles
		}
	]);
	expect([...result.values()]).toEqual(tiles);
});

it('coordinates start with the row for horizontal words', () => {
	expect(coordinates({ row: 7, col: 6, direction: 'horizontal' })).toBe('8G');
	expect(coordinates({ row: 7, col: 6, direction: 'vertical' })).toBe('G8');
});
