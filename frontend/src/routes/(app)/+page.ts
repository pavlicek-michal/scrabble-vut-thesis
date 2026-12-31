import { api } from '#lib/api.ts';
import { byUrgency } from '#lib/game/order.ts';
import { wasRunning } from '#lib/game/session.svelte.ts';
import { installedFrom } from '#lib/invitation.ts';
import { isOffline, orErrorPage } from '#lib/load.ts';
import { recall, remember } from '#lib/memory.ts';
import { redirect } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, url }) => {
	const code = installedFrom(url);
	if (code) redirect(303, `/pozvanka/${encodeURIComponent(code)}`);
	const { user, stale } = await parent();
	if (!user?.email) return { ended: [], running: [] };
	try {
		const games = await api.games(fetch);
		const running = games.filter((game) => !game.result).toSorted(byUrgency);
		remember({ user, running });
		// they ended while the player was away, so the result hasn't been seen yet
		const ended = games.filter((game) => game.result && wasRunning(game.id));
		return { ended, running, stale };
	} catch (cause) {
		if (!isOffline(cause)) return orErrorPage(cause);
		return { ended: [], running: recall()?.running ?? [], stale: true };
	}
};
