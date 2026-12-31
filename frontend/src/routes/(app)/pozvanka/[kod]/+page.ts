import { error, redirect } from '@sveltejs/kit';
import { api, ApiError } from '#lib/api.ts';
import { finishInvitation } from '#lib/invitation.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => {
	const invitation = await api.invitation(params.kod, fetch).catch((cause) => {
		if (cause instanceof ApiError) {
			if (cause.status === 404) finishInvitation(params.kod);
			error(cause.status || 503, cause.status === 404 ? 'Tahle pozvánka neexistuje.' : cause.text);
		}
		throw cause;
	});
	if (invitation.accepted || invitation.mine) finishInvitation(params.kod);
	// the link stays the way back to the game
	if (invitation.gameId) redirect(303, `/hra/${invitation.gameId}`);
	return { invitation };
};
