import { ApiError, api } from '#lib/api.ts';
import type { LayoutLoad } from './$types';

// everything is rendered in the browser, the backend only serves files and data
export const ssr = false;

export const load: LayoutLoad = async ({ fetch }) => {
	try {
		return { user: await api.me(fetch) };
	} catch (error) {
		// the main page is shown even without the server
		if (error instanceof ApiError && error.code === 'offline') return { user: null };
		throw error;
	}
};
