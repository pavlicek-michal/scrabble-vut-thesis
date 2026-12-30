import type { Move, Side } from './types.ts';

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

/** What happened in the move, without the player. */
export function describeMove(move: Move): string {
	switch (move.type) {
		case 'play':
			return `${plainWord(move.word)} za ${points(move.points)}`;
		case 'exchange':
			return `výměna ${count(move.count, 'písmene', 'písmen', 'písmen')}`;
		case 'pass':
			return 'vynechaný tah';
		case 'resign':
			return 'vzdaná hra';
	}
}

export const LEVELS = [
	{ name: 'Lehký', description: 'Bere vždycky tah za nejvíc bodů.' },
	{ name: 'Střední', description: 'Myslí i na písmena, která mu zůstanou.' },
	{
		name: 'Těžký',
		description: 'Zkouší dopředu tvoje odpovědi. Na konci hry mu tah trvá i minutu.'
	}
] as const;
