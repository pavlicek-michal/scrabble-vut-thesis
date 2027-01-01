import type { Candidate, Game, Move, Side } from './types.ts';

/** "1 žolík", "2 žolíci", "5 žolíků" */
export function count(n: number, one: string, few: string, many: string): string {
	const size = Math.abs(n);
	return `${n} ${size === 1 ? one : size >= 2 && size <= 4 ? few : many}`;
}

export const points = (n: number) => count(n, 'bod', 'body', 'bodů');

export function playerName(side: Side): string {
	return side.nickname ?? 'Počítač';
}

/** "(P)Ité" → "PITÉ" */
export function plainWord(word: string): string {
	return word.replace(/[()]/g, '').toUpperCase();
}

/** The word, or what else the player did. */
export function moveName(move: Move | Candidate): string {
	return move.type === 'play' ? plainWord(move.word) : describeMove(move);
}

/** What happened in the move, without the player. */
export function describeMove(move: Move | Candidate): string {
	switch (move.type) {
		case 'play':
			return `${plainWord(move.word)} za ${points(move.points)}`;
		case 'exchange':
			return move.letters
				? `výměna ${move.letters.replaceAll('*', '★')}`
				: `výměna ${count(move.count, 'písmene', 'písmen', 'písmen')}`;
		case 'pass':
			return 'vynechaný tah';
		case 'resign':
			return 'vzdaná hra';
	}
}

/** From the weakest. `difficulty` is the number that the backend knows the level by. */
export const LEVELS = [
	{ difficulty: 3, name: 'Nejlehčí' },
	{ difficulty: 4, name: 'Lehký' },
	{ difficulty: 0, name: 'Střední' },
	{ difficulty: 1, name: 'Těžký' },
	{ difficulty: 2, name: 'Nejtěžší' }
] as const;

/** What a tab of the browser says. The opponent is first, the end is often cut off. */
export function gameTitle(game: Game): string {
	const { difficulty, league, result, yourTurn } = game;
	const level = LEVELS.find((level) => level.difficulty === difficulty);
	const name = playerName(game.opponent);
	const where = league?.name ?? level?.name.toLowerCase();
	const state = result ? { won: 'výhra', lost: 'prohra', draw: 'remíza' }[result.outcome] : null;
	// the computer plays at once, so it is always the player's turn
	const news = state ?? (yourTurn && !level ? 'jsi na tahu' : null);
	return `${name}${news ? `: ${news}` : ''}${where ? ` (${where})` : ''} – Slovosled`;
}
