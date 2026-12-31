import { error } from '@sveltejs/kit';
import { ApiError } from './api.ts';
import type { User } from './types.ts';

export const isOffline = (cause: unknown) => cause instanceof ApiError && cause.code === 'offline';

/** Turns errors of the server into error pages. The one for an outage waits for the server. */
export function orErrorPage(cause: unknown): never {
	if (cause instanceof ApiError) error(cause.status || 503, cause.text);
	throw cause;
}

/** How long the first page waits for the server before it shows what it remembers. */
const PATIENCE = 300;
let started = false;
let late: Promise<User | null> | null = null;

/** Whether the first answer of the server takes long. Then `lateAnswer` has it. */
export async function isLate(answer: Promise<User | null>): Promise<boolean> {
	if (started) return false;
	started = true;
	const timeout = new Promise<'late'>((resolve) => setTimeout(() => resolve('late'), PATIENCE));
	const first = await Promise.race([answer.catch(() => null), timeout]);
	if (first === 'late') late = answer;
	return first === 'late';
}

/** Waits for the late answer. */
export const lateAnswer = () => late?.catch(() => null) ?? Promise.resolve(null);

/** The late answer, only once. */
export function takeLateAnswer() {
	const answer = late;
	late = null;
	return answer;
}
