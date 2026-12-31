import { error } from '@sveltejs/kit';
import { ApiError } from './api.ts';

export const isOffline = (cause: unknown) => cause instanceof ApiError && cause.code === 'offline';

/** Turns errors of the server into error pages. The one for an outage waits for the server. */
export function orErrorPage(cause: unknown): never {
	if (cause instanceof ApiError) error(cause.status || 503, cause.text);
	throw cause;
}
