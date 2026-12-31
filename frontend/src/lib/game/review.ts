import { points } from '../text.ts';
import type { Candidate, Game, Move } from '../types.ts';

/** How much worse the played move was than the best one. */
export type Review = {
	best: Candidate;
	played: Candidate;
	/** In the points of the evaluation. */
	loss: number;
};

/** Null for moves that can't be compared: giving up, or an exchange of unknown letters. */
export function review(candidates: Candidate[]): Review | null {
	const best = candidates[0];
	const played = candidates.find((candidate) => candidate.played);
	return best && played ? { best, played, loss: Math.max(0, best.value - played.value) } : null;
}

export type Grade = 'best' | 'good' | 'weak' | 'bad';

export function grade(loss: number): Grade {
	if (loss < 0.05) return 'best';
	if (loss < 6) return 'good';
	return loss < 15 ? 'weak' : 'bad';
}

export const pointsOf = (candidate: Candidate) =>
	candidate.type === 'play' ? candidate.points : 0;

export const percent = (chance: number) => `${Math.round(100 * chance)}\u00a0%`;

/** How the move changed the chance to win. Null if it isn't known. */
export function chanceLost({ best, played }: Review): string | null {
	if (best.chance === null || played.chance === null) return null;
	if (best.chance - played.chance < 0.02) return 'na výsledku to nic nezměnilo';
	return `výhra ${Math.round(100 * best.chance)} → ${percent(played.chance)}`;
}

/** What the best move would have brought instead of the played one. */
export function explain({ best, played, loss }: Review): string {
	if (best.method === 'exact' || best.method === 'search') {
		const wins = (best.chance ?? 0) > (played.chance ?? 0);
		const end = wins && best.chance === 1 ? ' a stačilo by to k výhře' : '';
		const about = best.method === 'exact' ? '' : 'asi ';
		return `Do konce hry by to vyneslo ${about}o ${points(loss)} víc${end}.`;
	}
	if (best.method === 'simulation') {
		const chances = [best, played].map((candidate) => percent(candidate.chance ?? 0));
		return chances[0] === chances[1]
			? `Šance na výhru je stejná, ${chances[0]}.`
			: `Šance na výhru by byla ${chances[0]}, takhle je ${chances[1]}.`;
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
