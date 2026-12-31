import { api } from '#lib/api.ts';
import { byUrgency } from '#lib/game/order.ts';
import { installedFrom } from '#lib/invitation.ts';
import { redirect } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, url }) => {
	const code = installedFrom(url);
	if (code) redirect(303, `/pozvanka/${encodeURIComponent(code)}`);
	const { user } = await parent();
	const games = user?.email ? await api.games(fetch) : [];
	return { running: games.filter((game) => !game.result).toSorted(byUrgency) };
};
