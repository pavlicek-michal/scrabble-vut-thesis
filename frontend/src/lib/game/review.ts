import { points } from '../text.ts';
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

/** What the best move would have brought instead of the played one. */
export function explain({ best, played }: Review): string {
	// only these values are the points plus the price of the letters that stay
	if (!played || best.method !== 'static' || played.method !== 'static') return '';
	const score = best.score - played.score;
	const letters = best.value - best.score - (played.value - played.score);
	const difference =
		score === 0 ? 'Stejně bodů' : `O ${points(Math.abs(score))} ${score > 0 ? 'víc' : 'míň'}`;
	if (letters >= 1) {
		return `${difference}${score > 0 ? ' a' : ', ale'} zůstala by lepší písmena.`;
	}
	if (letters <= -1) return `${difference}, i když by zůstala horší písmena.`;
	return `${difference}.`;
}

/** [player, opponent] after 0, 1, 2... moves, `final` at the end of the game. */
export function scores(moves: Move[], final: [number, number]): [number, number][] {
	let [me, opponent] = [0, 0];
	const result = moves.map((move): [number, number] => {
		if (move.type === 'play') {
			if (move.mine) me += move.points;
			else opponent += move.points;
		}
		return [me, opponent];
	});
	// letters left on the racks are counted at the end
	if (result.length) result[result.length - 1] = final;
	return [[0, 0], ...result];
}
