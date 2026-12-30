// The start of a game that the engine played, for the home page.
import type { PlacedTile } from './types.ts';

const MOVES: [row: number, col: number, letter: string, joker: boolean][][] = [
	[
		[7, 3, 'Z', false],
		[7, 4, 'I', false],
		[7, 5, 'N', true],
		[7, 6, 'Č', false],
		[7, 7, 'I', false]
	],
	[
		[6, 6, 'U', false],
		[6, 7, 'M', false],
		[6, 8, 'Ě', false],
		[6, 9, 'N', false],
		[6, 10, 'A', false]
	],
	[
		[3, 4, 'Ž', false],
		[4, 4, 'A', false],
		[5, 4, 'M', false],
		[6, 4, 'P', false],
		[8, 4, 'Ó', false],
		[9, 4, 'N', false]
	],
	[
		[10, 3, 'V', false],
		[10, 4, 'Y', true],
		[10, 5, 'M', false],
		[10, 6, 'Í', false],
		[10, 7, 'R', false],
		[10, 8, 'A', false],
		[10, 9, 'L', false]
	],
	[
		[11, 7, 'U', false],
		[12, 7, 'N', false],
		[13, 7, 'C', false],
		[14, 7, 'Á', false]
	],
	[
		[5, 0, 'A', false],
		[5, 1, 'X', false],
		[5, 2, 'I', false],
		[5, 3, 'O', false]
	],
	[
		[3, 0, 'S', false],
		[3, 1, 'E', false],
		[3, 2, 'Ř', false],
		[3, 3, 'E', false]
	],
	[
		[8, 7, 'S', false],
		[8, 8, 'E', false],
		[8, 9, 'K', false],
		[8, 10, 'C', false],
		[8, 11, 'Í', false],
		[8, 12, 'C', false],
		[8, 13, 'H', false]
	],
	[
		[4, 0, 'P', false],
		[6, 0, 'V', false],
		[7, 0, 'É', false],
		[8, 0, 'H', false],
		[9, 0, 'O', false]
	],
	[[5, 5, 'Ů', false]],
	[
		[10, 10, 'A', false],
		[11, 10, 'U', false],
		[12, 10, 'T', false],
		[13, 10, 'O', false]
	],
	[
		[5, 10, 'K', false],
		[5, 11, 'L', false],
		[5, 12, 'O', false],
		[5, 13, 'F', false],
		[5, 14, 'E', false]
	]
];

/** Tiles of each move. */
export const DEMO: PlacedTile[][] = MOVES.map((move) =>
	move.map(([row, col, letter, joker]) => ({ row, col, letter, joker }))
);
