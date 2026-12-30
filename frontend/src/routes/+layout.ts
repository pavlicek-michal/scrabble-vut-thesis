import { api } from '#lib/api.ts';
import type { LayoutLoad } from './$types';

// everything is rendered in the browser, the backend only serves files and data
export const ssr = false;

export const load: LayoutLoad = async ({ fetch }) => ({ user: await api.me(fetch) });
