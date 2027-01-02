import { api } from '#lib/api.ts';
import { orErrorPage } from '#lib/load.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => {
	const [game, saved] = await Promise.all([
		api.game(params.id, fetch).catch(orErrorPage),
		// without them the page asks for every position
		api.savedAnalyses(params.id, fetch).catch(() => [])
	]);
	return { game, saved };
};
