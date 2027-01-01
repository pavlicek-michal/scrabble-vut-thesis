import { expect, it, vi } from 'vitest';
import type { Game } from '../types.ts';
import { GameSession } from './session.svelte.ts';

vi.mock('../sound.ts', () => ({ playSound: () => {} }));

function session(rack: string, word = '') {
	const tiles = [...word].map((letter, i) => ({ row: 7, col: 7 + i, letter, joker: false }));
	const position = { word, row: 7, col: 7, direction: 'horizontal', points: 1 } as const;
	const game: Game = {
		id: 'g',
		difficulty: 0,
		untimed: false,
		league: null,
		createdAt: 0,
		yourTurn: true,
		me: { nickname: 'Jan', score: 0 },
		opponent: { nickname: null, score: 0 },
		rack,
		unseen: '',
		bagCount: 80,
		moves: word ? [{ mine: false, rack: null, type: 'play', ...position, tiles }] : [],
		result: null,
		opponentRack: null,
		claimIn: null
	};
	return new GameSession(game, () => {});
}
const word = (s: GameSession) => s.laid.map((t) => `${t.letter}${t.row},${t.col}`).join(' ');

it('typing lays tiles and jumps over older letters', () => {
	const s = session('SAŤ*XYZ', 'PO');
	s.chooseSquare(6, 7);
	s.chooseSquare(6, 7); // the second tap turns the direction
	expect(s.cursor?.direction).toBe('vertical');
	expect(s.type('S', false)).toBe(true);
	expect(s.cursor).toMatchObject({ row: 8, col: 7 });
	expect(s.type('T', false)).toBe(true); // Ť from a keyboard without accents
	expect(s.type('T', false)).toBe(true); // now only the joker is left
	expect(s.type('T', false)).toBe(false);
	expect(s.laid.at(-1)?.joker).toBe(true);
	expect(s.laid).toHaveLength(3);

	s.erase();
	s.erase();
	s.erase();
	expect(word(s)).toBe('');
	expect(s.cursor).toMatchObject({ row: 6, col: 7 });
});

it('a selected tile goes to the chosen square', () => {
	const s = session('ABCDEFG', 'PO');
	s.selected = s.tiles[1]!.id;
	expect(s.chooseSquare(7, 7)).toBeNull(); // occupied
	expect(s.chooseSquare(8, 8)).toBe(s.tiles[1]!.id);
	expect(word(s)).toBe('B8,8');
	expect(s.selected).toBeNull();
});

it('the cursor stays on the board', () => {
	const s = session('ABCDEFG');
	s.chooseSquare(0, 14);
	s.moveCursor('horizontal', 1);
	expect(s.cursor).toMatchObject({ row: 0, col: 14 });
	s.type('A', false);
	expect(s.cursor).toBeNull();
	expect(s.type('B', false)).toBe(false);
	s.erase();
	expect(s.cursor).toMatchObject({ row: 0, col: 14 });
});

it('choosing the same square turns the cursor and then removes it', () => {
	const s = session('ABCDEFG');
	s.chooseSquare(7, 7);
	expect(s.cursor?.direction).toBe('horizontal');
	s.chooseSquare(7, 7);
	expect(s.cursor?.direction).toBe('vertical');
	s.chooseSquare(7, 7);
	expect(s.cursor).toBeNull();
});

it('only words from the dictionary can be put aside', () => {
	const s = session('ABCDEFG', 'PO');
	s.layPlay([{ row: 7, col: 9, letter: 'A', joker: false }]);
	expect(word(s)).toBe('A7,9');
	s.savePlay(); // nobody knows yet whether it is a word
	expect(s.plays).toHaveLength(0);
	expect(word(s)).toBe('A7,9');
});

it('a tile laid on another one swaps with it', () => {
	const s = session('ABCDEFG');
	const order = () => s.tiles.map((tile) => tile.letter).join('');
	const [a, b] = [s.tiles[0]!.id, s.tiles[1]!.id];
	s.lay(a, 7, 7);
	s.lay(b, 7, 8);
	s.lay(a, 7, 8);
	expect(s.laidAt(7, 8)?.letter).toBe('A');
	expect(s.laidAt(7, 7)?.letter).toBe('B');
	// from the rack: the other one gets its place there
	s.lay(s.tiles[4]!.id, 7, 7);
	expect(s.laidAt(7, 7)?.letter).toBe('E');
	expect(order()).toBe('AECDBFG');
	expect(s.laid).toHaveLength(2);
});
