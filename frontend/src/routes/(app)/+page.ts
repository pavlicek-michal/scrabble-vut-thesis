import { api } from '#lib/api.ts';
import { byUrgency } from '#lib/game/order.ts';
import { wasRunning } from '#lib/game/session.svelte.ts';
import { installedFrom } from '#lib/invitation.ts';
import { isOffline, orErrorPage } from '#lib/load.ts';
import { recall, remember } from '#lib/memory.ts';
import { redirect } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, url }) => {
	const invitation = installedFrom(url);
	if (invitation) redirect(303, invitation);
	// asked together with who is signed in, when the app remembers somebody
	const ask = () => Promise.all([api.games(fetch), api.leagues(fetch)]);
	const early = recall()?.user.email ? ask() : null;
	early?.catch(() => {}); // handled below, if they are still needed
	const { user, stale } = await parent();
	if (!user?.email) return { ended: [], running: [], leagues: [] };
	// the server is away or hasn't answered yet, the layout asks again
	if (stale) return { ended: [], running: recall()?.running ?? [], leagues: [] };
	try {
		const [games, leagues] = await (early ?? ask());
		const running = games.filter((game) => !game.result).toSorted(byUrgency);
		remember({ user, running });
		// they ended while the player was away, so the result hasn't been seen yet
		const ended = games.filter((game) => game.result && wasRunning(game.id));
		return { ended, running, leagues };
	} catch (cause) {
		if (!isOffline(cause)) return orErrorPage(cause);
		return { ended: [], running: recall()?.running ?? [], leagues: [], stale: true };
	}
};
