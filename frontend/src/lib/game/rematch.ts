import { api } from '../api.ts';
import type { Game } from '../types.ts';

/** Starts another game like this one. Returns where it is played. */
export async function rematch({ id, difficulty, untimed }: Game): Promise<string> {
	if (untimed) return `/hra/${(await api.rematch(id)).gameId}`;
	if (difficulty === null) return '/hledani-hry';
	return `/hra/${(await api.startComputerGame(difficulty)).id}`;
}

export function rematchLabel({ difficulty, untimed, league }: Game): string {
	if (league) return 'Další hra v lize';
	return difficulty === null && !untimed ? 'Najít dalšího soupeře' : 'Hrát znovu';
}
