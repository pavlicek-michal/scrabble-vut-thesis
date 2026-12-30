import { expect, it } from 'vitest';
import type { Candidate, Move } from '../types.ts';
import { grade, review } from './review.ts';

function candidate(value: number, col: number): Candidate {
	const tiles = [
		{ row: 7, col, letter: 'A', joker: false },
		{ row: 7, col: col + 1, letter: 'Ž', joker: false }
	];
	const place = { row: 7, col, direction: 'horizontal' } as const;
	return { word: 'AŽ', ...place, score: 10, value, method: 'static', leave: '', tiles };
}
const play = (from: Candidate): Move => ({
	...from,
	tiles: from.tiles.toReversed(),
	type: 'play',
	points: from.score,
	mine: true,
	rack: null
});

it('compares the played move with the best one', () => {
	const found = [candidate(30, 7), candidate(22.5, 6), candidate(9, 5)];
	expect(review(play(found[0]!), found)?.loss).toBe(0);
	expect(review(play(found[1]!), found)).toMatchObject({ loss: 7.5, played: found[1] });
	// not among the candidates: at least as bad as the last one
	expect(review(play(candidate(1, 3)), found)).toMatchObject({ loss: 21, played: undefined });
	expect(review({ type: 'pass', mine: true, rack: null }, found)?.loss).toBe(30);
	expect(review({ type: 'exchange', count: 2, mine: true, rack: null }, found)).toBeNull();
	expect(review({ type: 'pass', mine: true, rack: null }, [])).toBeNull();
});

it('grades the loss', () => {
	expect([0, 3, 10, 40].map(grade)).toEqual(['best', 'good', 'weak', 'bad']);
});
