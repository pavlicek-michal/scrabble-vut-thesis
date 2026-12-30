import { error } from '@sveltejs/kit';
import { api, ApiError } from '#lib/api.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => {
	try {
		return { game: await api.game(params.id, fetch) };
	} catch (cause) {
		if (cause instanceof ApiError) error(cause.status || 503, cause.text);
		throw cause;
	}
};
