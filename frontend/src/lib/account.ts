import { refreshAll } from '$app/navigation';
import { page } from '$app/state';
import { api } from './api.ts';

/** Visitors without an account become guests when they start their first game. */
export async function ensureUser(): Promise<void> {
	if (page.data.user) return;
	await api.guest();
	await refreshAll();
}
