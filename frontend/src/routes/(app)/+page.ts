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
	// asked together with who is signed in, when the app remembers somebody
	const early = recall()?.user.email ? api.games(fetch) : null;
	early?.catch(() => {}); // handled below, if they are still needed
	const { user, stale } = await parent();
	if (!user?.email) return { ended: [], running: [] };
	// the server is away or hasn't answered yet, the layout asks again
	if (stale) return { ended: [], running: recall()?.running ?? [] };
	try {
		const games = await (early ?? api.games(fetch));
		const running = games.filter((game) => !game.result).toSorted(byUrgency);
		remember({ user, running });
		// they ended while the player was away, so the result hasn't been seen yet
		const ended = games.filter((game) => game.result && wasRunning(game.id));
		return { ended, running };
	} catch (cause) {
		if (!isOffline(cause)) return orErrorPage(cause);
		return { ended: [], running: recall()?.running ?? [], stale: true };
	}
};
