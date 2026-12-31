import type { Candidate, Move, Side } from './types.ts';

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

/** `difficulty` is the number that the backend knows the level by. */
export const LEVELS = [
	{ difficulty: 3, name: 'Nejlehčí', description: 'Hraje krátká slova za pár bodů.' },
	{ difficulty: 4, name: 'Lehký', description: 'Hraje průměrná slova, na body nespěchá.' },
	{ difficulty: 0, name: 'Střední', description: 'Bere vždycky tah za nejvíc bodů.' },
	{ difficulty: 1, name: 'Těžký', description: 'Myslí i na písmena, která mu zůstanou.' },
	{
		difficulty: 2,
		name: 'Nejtěžší',
		description: 'Zkouší dopředu tvoje odpovědi. Na konci hry ví, co ti zbylo.'
	}
] as const;
