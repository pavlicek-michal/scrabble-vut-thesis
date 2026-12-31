import { api } from '#lib/api.ts';
import { isOffline, orErrorPage } from '#lib/load.ts';
import { forget, recall, remember } from '#lib/memory.ts';
import type { LayoutLoad } from './$types';

// everything is rendered in the browser, the backend only serves files and data
export const ssr = false;

export const load: LayoutLoad = async ({ fetch }) => {
	try {
		const user = await api.me(fetch);
		const last = recall();
		if (!user) forget();
		else remember({ user, running: last?.user.id === user.id ? last.running : [] });
		return { user, stale: false };
	} catch (cause) {
		// the main page is shown even without the server, it isn't the same as being signed out
		if (isOffline(cause)) return { user: recall()?.user ?? null, stale: true };
		return orErrorPage(cause);
	}
};
