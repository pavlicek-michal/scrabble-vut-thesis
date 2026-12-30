import { api } from '#lib/api.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent }) => {
	const { user } = await parent();
	const games = user ? await api.games(fetch) : [];
	return { running: games.filter((game) => !game.result) };
};
