import type { Game } from '../types.ts';

/** People wait longer than the computer minds, and those who wait for the player come first. */
export function byUrgency(a: Game, b: Game): number {
	const rank = (game: Game) => (game.difficulty === null ? 0 : 2) + (game.yourTurn ? 0 : 1);
	return rank(a) - rank(b);
}
