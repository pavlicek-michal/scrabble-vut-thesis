import { returnPath } from '#lib/account.ts';
import { redirect } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ parent, url }) => {
	const { user } = await parent();
	if (user?.email) redirect(303, returnPath(url));
};
