import { expect, it } from 'vitest';
import { createTile, laidTiles, reorder, shuffle, updateRack, type RackTile } from './rack.ts';

const letters = (tiles: RackTile[]) => tiles.map((tile) => tile.letter).join('');
const rack = (text: string) => [...text].map(createTile);

it('updateRack keeps the order and adds new letters to the end', () => {
	const tiles = rack('ABCA');
	const updated = updateRack(tiles, 'XACA');
	expect(letters(updated)).toBe('ACAX');
	expect(updated[0]).toBe(tiles[0]);
	expect(letters(updateRack(tiles, ''))).toBe('');
});

it('laidTiles skips the rack and jokers without a letter', () => {
	const [a, b, joker, unset] = rack('AB**') as [RackTile, RackTile, RackTile, RackTile];
	const square = { row: 1, col: 2 };
	expect(
		laidTiles([{ ...a, square }, b, { ...joker, square, chosen: 'Ž' }, { ...unset, square }])
	).toEqual([
		{ ...square, letter: 'A', joker: false },
		{ ...square, letter: 'Ž', joker: true }
	]);
});

it('reorder moves a tile in both directions', () => {
	const tiles = rack('ABCD');
	const id = (index: number) => tiles[index]!.id;
	expect(letters(reorder(tiles, id(0), 2))).toBe('BCAD');
	expect(letters(reorder(tiles, id(3), 1))).toBe('ADBC');
	expect(reorder(tiles, id(0), -1)).toBe(tiles);
});

it('reorder pushes tiles only to the nearest gap', () => {
	// lowercase letters are on the board
	const order = (text: string, letter: string, to: number) => {
		const tiles = rack(text).map((tile) =>
			tile.letter === tile.letter.toLowerCase() ? { ...tile, square: { row: 0, col: 0 } } : tile
		);
		const moved = tiles.find((tile) => tile.letter === letter)!;
		return letters(reorder(tiles, moved.id, to));
	};
	expect(order('DBĎaGjs', 's', 1)).toBe('DsBĎGja');
	expect(order('DBĎaGjs', 's', 3)).toBe('DBĎsGja');
	expect(order('DBĎaGjs', 's', 4)).toBe('DBĎasGj');
	expect(order('DaBCE', 'E', 2)).toBe('DBECa');
	expect(order('DaBCE', 'D', 1)).toBe('aDBCE');
});

it('shuffle keeps all tiles', () => {
	const tiles = rack('ABCDEFG');
	expect(letters(shuffle(tiles).toSorted((a, b) => a.id - b.id))).toBe('ABCDEFG');
});
