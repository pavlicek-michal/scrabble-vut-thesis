import { expect, it } from 'vitest';
import type { Candidate, Game, Move } from '../types.ts';
import {
	byHarm,
	chanceLost,
	chances,
	explain,
	grade,
	review,
	scores,
	usesAll,
	type Review
} from './review.ts';

function candidate(points: number, value: number, more: Partial<Candidate> = {}): Candidate {
	const place = { word: 'AŽ', row: 7, col: 7, direction: 'horizontal', tiles: [] } as const;
	const judged = {
		value,
		chance: null,
		error: 0,
		method: 'static',
		leave: '',
		played: false
	} as const;
	return { type: 'play', ...place, tiles: [], points, ...judged, ...more } as Candidate;
}

it('compares the played move with the best one', () => {
	const best = candidate(20, 30);
	const played = candidate(20, 22.5, { played: true });
	expect(review([best, played])).toEqual({ best, played, loss: 7.5, risk: 0 });
	expect(review([played, best])?.loss).toBe(0);
	const exchange = candidate(0, 3, { type: 'exchange', count: 2, letters: 'ČŘ', played: true });
	expect(review([best, exchange])?.loss).toBe(27);
	expect(review([best])).toBeNull();
	expect(review([])).toBeNull();
});

const judged = (loss: number, chances?: [number, number], method = 'simulation') => {
	const [best, played] = chances ?? [null, null];
	const more = { method, error: 0.5 } as Partial<Candidate>;
	return review([
		candidate(20, 20, { ...more, chance: best }),
		candidate(20, 20 - loss, { ...more, chance: played, played: true })
	])!;
};

it('does not take luck for a mistake', () => {
	expect(judged(0.9).loss).toBe(0); // two standard errors
	expect(judged(1.1).loss).toBeCloseTo(1.1);
	expect(judged(0.9, [1, 1], 'static').loss).toBe(0);
	expect(judged(0.9, [1, 1], 'exact').loss).toBeCloseTo(0.9);
});

it('grades the loss', () => {
	expect([0, 3, 10, 40].map((loss) => grade(judged(loss)))).toEqual([
		'best',
		'good',
		'weak',
		'bad'
	]);
	// a few points that lost the game, and many that changed nothing
	const lost = judged(3, [1, 0], 'exact');
	const harmless = judged(30, [1, 1], 'exact');
	expect([lost, harmless].map(grade)).toEqual(['bad', 'weak']);
	expect([harmless, judged(10, [0.5, 0.4]), lost].toSorted(byHarm)[0]).toBe(lost);
	expect([lost, harmless].map(chanceLost)).toEqual([
		'výhra 100 → 0\u00a0%',
		'na výsledku to nic nezměnilo'
	]);
	expect(chanceLost(judged(3, [1, 0], 'search') as Review)).toBe('výhra asi 100 → 0\u00a0%');
});

it('explains the difference', () => {
	const text = (best: Candidate, played: Candidate) =>
		explain({ best, played, loss: best.value - played.value });
	const played = candidate(20, 20);
	expect(text(candidate(30, 34), played)).toBe('O 10 bodů víc a zůstala by lepší písmena.');
	expect(text(candidate(22, 20), candidate(20, 24))).toBe(
		'O 2 body víc, i když by zůstala horší písmena.'
	);
	expect(text(candidate(19, 26), played)).toBe('O 1 bod míň, ale zůstala by lepší písmena.');
	expect(text(candidate(20, 26), played)).toBe('Stejně bodů, ale zůstala by lepší písmena.');
	expect(text(candidate(30, 30), played)).toBe('O 10 bodů víc.');
});

it('explains the searches', () => {
	const text = (method: Candidate['method'], [best, played]: [number, number]) =>
		explain({
			best: candidate(10, 12, { method, chance: best }),
			played: candidate(10, 7, { method, chance: played }),
			loss: 5
		});
	expect(text('exact', [1, 1])).toBe('Do konce hry by to vyneslo o 5 bodů víc.');
	expect(text('exact', [1, 0])).toBe(
		'Do konce hry by to vyneslo o 5 bodů víc a stačilo by to k výhře.'
	);
	expect(text('search', [0, 0])).toBe('Do konce hry by to vyneslo asi o 5 bodů víc.');
	expect(text('simulation', [0.62, 0.541])).toBe(
		'Šance na výhru by byla 62\u00a0%, takhle je 54\u00a0%.'
	);
	expect(text('simulation', [0.62, 0.621])).toBe('Šance na výhru je skoro stejná, 62\u00a0%.');
});

it('shows the chances of the player', () => {
	const move = (mine: boolean): Move => ({ type: 'pass', mine, rack: null });
	const game = {
		moves: [move(true), move(false), move(true)],
		result: { outcome: 'won', reason: 'finished' }
	} as Game;
	const found = [[candidate(9, 9, { chance: 0.6 })], [candidate(9, 9, { chance: 0.7 })], []];
	expect(chances(game, found)).toEqual([
		[60, 40],
		[30, 70],
		[30, 70],
		[100, 0]
	]);
});

it('counts the score after every move', () => {
	const mine = { ...candidate(12, 0), mine: true, rack: null } as Move;
	const theirs: Move = { ...mine, mine: false, points: 20 } as Move;
	const pass: Move = { type: 'pass', mine: true, rack: null };
	expect(scores([mine, theirs, pass], [7, 25])).toEqual([
		[0, 0],
		[12, 0],
		[12, 20],
		[7, 25]
	]);
	expect(scores([], [0, 0])).toEqual([[0, 0]]);
});

it('knows when all the letters of the rack were used', () => {
	const tiles = (count: number) => Array.from({ length: count }, () => ({}));
	expect(usesAll(candidate(70, 70, { tiles: tiles(7) } as Partial<Candidate>))).toBe(true);
	expect(usesAll(candidate(70, 70, { tiles: tiles(6) } as Partial<Candidate>))).toBe(false);
	expect(usesAll({ type: 'pass' } as Move)).toBe(false);
});
