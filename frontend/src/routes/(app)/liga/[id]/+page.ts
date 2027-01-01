import { error } from '@sveltejs/kit';
import { api, ApiError } from '#lib/api.ts';
import { finishInvitation } from '#lib/invitation.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => {
	const league = await api.league(params.id, fetch).catch((cause) => {
		if (cause instanceof ApiError) {
			if (cause.status === 404) finishInvitation(params.id);
			error(cause.status || 503, cause.status === 404 ? 'Tahle liga neexistuje.' : cause.text);
		}
		throw cause;
	});
	if (league.member) finishInvitation(params.id);
	return { league };
};
