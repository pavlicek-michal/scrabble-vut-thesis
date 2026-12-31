import { registration, signIn } from '#lib/account.ts';
import { server } from '#lib/connection.svelte.ts';
import { error, redirect } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ parent, url, untrack }) => {
	const { user } = await parent();
	if (!user && !server.reachable) error(503, 'Server teď není dostupný. Zkus to za chvíli.');
	const path = untrack(() => url.pathname + url.search);
	if (!user) redirect(303, signIn(path));
	// their games stay after the registration
	if (!user.email) redirect(303, registration(path));
	return { user };
};
