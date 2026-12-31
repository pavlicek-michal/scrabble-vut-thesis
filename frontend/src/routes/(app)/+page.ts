import { api } from '#lib/api.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent }) => {
	const { user } = await parent();
	const games = user ? await api.games(fetch) : [];
	const running = games.filter((game) => !game.result);
	// games that wait for the player come first
	return { running: running.toSorted((a, b) => Number(b.yourTurn) - Number(a.yourTurn)) };
};
