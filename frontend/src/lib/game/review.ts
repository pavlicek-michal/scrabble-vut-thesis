import { points } from '../text.ts';
import type { Candidate, Game, Move } from '../types.ts';
import { RACK_SIZE } from './rules.ts';

/** How much worse the played move was than the best one. */
export type Review = {
	best: Candidate;
	played: Candidate;
	/** In the points of the evaluation. */
	loss: number;
	/** The part of the chance to win that the move lost, zero if it isn't known. */
	risk: number;
};

/** The value of the letters that stay is only an estimate, less than this says nothing. */
const ESTIMATE = 1;
/** So many standard errors can be only luck in the simulation. */
const LUCK = 2;

/** By how many points is the move worse than the best one. Zero if the difference may be chance. */
export function lossOf(best: Candidate, move: Candidate): number {
	const loss = best.value - move.value;
	const noise = { static: ESTIMATE, simulation: LUCK * move.error, exact: 0, search: 0 };
	return loss <= noise[move.method] ? 0 : loss;
}

/** Null for moves that can't be compared: giving up, or an exchange of unknown letters. */
export function review(candidates: Candidate[]): Review | null {
	const best = candidates[0];
	const played = candidates.find((candidate) => candidate.played);
	if (!best || !played) return null;
	const loss = lossOf(best, played);
	const risk = loss && Math.max(0, (best.chance ?? 0) - (played.chance ?? 0));
	return { best, played, loss, risk };
}

export type Grade = 'best' | 'good' | 'weak' | 'bad';

/** A smaller change of the chance to win doesn't matter. */
const NOTHING = 0.02;

/** What a move did to the result matters more than points. */
export function grade({ loss, risk, played }: Review): Grade {
	if (loss === 0) return 'best';
	if (risk >= 0.15) return 'bad';
	const harmless = played.chance !== null && risk < NOTHING;
	if (loss >= 15 && !harmless) return 'bad';
	return risk >= 0.05 || loss >= 6 ? 'weak' : 'good';
}

/** Orders moves from the most harmful one. */
export function byHarm(a: Review, b: Review): number {
	const harm = ({ loss, risk }: Review) => 100 * risk + loss / 10;
	return harm(b) - harm(a);
}

export const pointsOf = (candidate: Candidate) =>
	candidate.type === 'play' ? candidate.points : 0;

/** A bingo: all the letters of the rack at once, which brings the bonus. */
export const usesAll = (move: Move | Candidate) =>
	move.type === 'play' && move.tiles.length === RACK_SIZE;

export const percent = (chance: number) => `${Math.round(100 * chance)}\u00a0%`;

/** How the move changed the chance to win. Null if it isn't known. */
export function chanceLost({ best, played, risk }: Review): string | null {
	if (best.chance === null || played.chance === null) return null;
	if (risk < NOTHING) return 'na výsledku to nic nezměnilo';
	const about = best.method === 'search' ? 'asi ' : '';
	return `výhra ${about}${Math.round(100 * best.chance)} → ${percent(played.chance)}`;
}

/** What the best move would have brought instead of the played one. */
export function explain({ best, played, loss }: Omit<Review, 'risk'>): string {
	if (best.method === 'exact' || best.method === 'search') {
		const wins = (best.chance ?? 0) > (played.chance ?? 0);
		const end = wins && best.chance === 1 ? ' a stačilo by to k výhře' : '';
		const about = best.method === 'exact' ? '' : 'asi ';
		return `Do konce hry by to vyneslo ${about}o ${points(loss)} víc${end}.`;
	}
	if (best.method === 'simulation') {
		const [possible, real] = [best.chance ?? 0, played.chance ?? 0];
		return possible - real < NOTHING
			? `Šance na výhru je skoro stejná, ${percent(real)}.`
			: `Šance na výhru by byla ${percent(possible)}, takhle je ${percent(real)}.`;
	}

	const difference = pointsOf(best) - pointsOf(played);
	const letters = best.value - pointsOf(best) - (played.value - pointsOf(played));
	const text =
		difference === 0
			? 'Stejně bodů'
			: `O ${points(Math.abs(difference))} ${difference > 0 ? 'víc' : 'míň'}`;
	if (letters >= 1) return `${text}${difference > 0 ? ' a' : ', ale'} zůstala by lepší písmena.`;
	if (letters <= -1) return `${text}, i když by zůstala horší písmena.`;
	return `${text}.`;
}

/**
 * Chances to win in percent, [player, opponent], before every move and at the end. They count with
 * the best move, so a drop after the player's own move is what the move lost.
 */
export function chances(game: Game, analysis: (Candidate[] | undefined)[]): [number, number][] {
	const result: [number, number][] = [];
	const add = (mine: number) => result.push([mine, 100 - mine]);
	game.moves.forEach((move, index) => {
		const chance = analysis[index]?.[0]?.chance;
		// nothing to judge: the same as before
		if (chance === undefined || chance === null) add(result.at(-1)?.[0] ?? 50);
		else add(Math.round(100 * (move.mine ? chance : 1 - chance)));
	});
	add({ won: 100, draw: 50, lost: 0 }[game.result?.outcome ?? 'draw']);
	return result;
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
