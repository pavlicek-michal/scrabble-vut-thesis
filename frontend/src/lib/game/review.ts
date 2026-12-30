import type { Candidate, Move } from '../types.ts';

/** How much worse the played move was than the best one. */
export type Review = {
	best: Candidate;
	/** The played move among the candidates, if it was found there. */
	played: Candidate | undefined;
	/** In the points of the evaluation; a lower bound when `played` is missing. */
	loss: number;
};

const squares = (tiles: Candidate['tiles']) =>
	tiles
		.map((tile) => `${tile.row},${tile.col},${tile.letter},${tile.joker}`)
		.toSorted()
		.join(' ');

/** Null for moves that can't be compared (exchanges, resignation, no word possible). */
export function review(move: Move, candidates: Candidate[]): Review | null {
	const best = candidates[0];
	if (!best) return null;
	if (move.type === 'pass') return { best, played: undefined, loss: Math.max(0, best.value) };
	if (move.type !== 'play') return null;
	const mine = squares(move.tiles);
	const played = candidates.find((candidate) => squares(candidate.tiles) === mine);
	const value = (played ?? candidates.at(-1)!).value;
	return { best, played, loss: Math.max(0, best.value - value) };
}

export type Grade = 'best' | 'good' | 'weak' | 'bad';

export function grade(loss: number): Grade {
	if (loss < 0.05) return 'best';
	if (loss < 6) return 'good';
	return loss < 15 ? 'weak' : 'bad';
}
