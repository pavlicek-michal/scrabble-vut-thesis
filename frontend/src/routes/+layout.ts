import { api } from '#lib/api.ts';
import { isLate, isOffline, orErrorPage, takeLateAnswer } from '#lib/load.ts';
import { forget, recall, remember } from '#lib/memory.ts';
import type { LayoutLoad } from './$types';

// everything is rendered in the browser, the backend only serves files and data
export const ssr = false;

export const load: LayoutLoad = async ({ fetch, url, untrack }) => {
	try {
		const answer = takeLateAnswer() ?? api.me(fetch);
		// the main page starts with what it showed the last time, the server can be slow at first
		if (untrack(() => url.pathname) === '/' && (await isLate(answer))) {
			const known = recall()?.user;
			if (known) return { user: known, stale: true };
		}
		const user = await answer;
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
