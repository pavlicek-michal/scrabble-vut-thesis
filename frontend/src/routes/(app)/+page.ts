import { api } from '#lib/api.ts';
import { installedFrom } from '#lib/invitation.ts';
import { redirect } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, url }) => {
	const code = installedFrom(url);
	if (code) redirect(303, `/pozvanka/${encodeURIComponent(code)}`);
	const { user } = await parent();
	const games = user?.email ? await api.games(fetch) : [];
	const running = games.filter((game) => !game.result);
	// games that wait for the player come first
	return { running: running.toSorted((a, b) => Number(b.yourTurn) - Number(a.yourTurn)) };
};
