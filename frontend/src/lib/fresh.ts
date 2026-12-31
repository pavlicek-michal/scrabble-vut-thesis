import { refreshAll } from '$app/navigation';
import { api } from './api.ts';
import { server } from './connection.svelte.ts';

const PERIOD = 30_000;

/**
 * Keeps the data of a page fresh: an app on a phone isn't loaded again when the player returns to
 * it. Returns a function that stops it.
 */
export function keepFresh(): () => void {
	const refresh = async () => {
		if (document.hidden) return;
		// without the server the page would be replaced by an error
		await api.me(fetch).catch(() => null);
		if (server.reachable) await refreshAll();
	};
	const timer = setInterval(refresh, PERIOD);
	document.addEventListener('visibilitychange', refresh);
	window.addEventListener('online', refresh);
	return () => {
		clearInterval(timer);
		document.removeEventListener('visibilitychange', refresh);
		window.removeEventListener('online', refresh);
	};
}
