import { expect, test } from 'vitest';
import type { Game } from '../types.ts';
import { byUrgency } from './order.ts';

test('games of people who wait come first', () => {
	const game = (id: string, difficulty: number | null, yourTurn: boolean) =>
		({ id, difficulty, yourTurn }) as Game;
	const games = [
		game('computer', 1, true),
		game('their turn', null, false),
		game('my turn', null, true),
		game('older computer', 1, true)
	];
	expect(games.toSorted(byUrgency).map(({ id }) => id)).toEqual([
		'my turn',
		'their turn',
		'computer',
		'older computer'
	]);
});
