import { api } from '#lib/api.ts';
import { orErrorPage } from '#lib/load.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => ({
	game: await api.game(params.id, fetch).catch(orErrorPage)
});
