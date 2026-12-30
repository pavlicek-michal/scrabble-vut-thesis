import { server } from '#lib/connection.svelte.ts';
import { error, redirect } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ parent }) => {
	const { user } = await parent();
	if (!user && !server.reachable) error(503, 'Server teď není dostupný. Zkus to za chvíli.');
	if (!user) redirect(303, '/prihlaseni');
	return { user };
};
