import { expect, it } from 'vitest';
import { api } from './api.ts';
import { server } from './connection.svelte.ts';

const answer = (body: string, status = 200) =>
	(async () => new Response(body, { status })) as typeof fetch;

it('knows whether the backend answered', async () => {
	const offline = { code: 'offline' };
	await expect(api.me(answer('The page could not be found', 404))).rejects.toMatchObject(offline);
	expect(server.reachable).toBe(false);
	expect(await api.me(answer('{"error":"signed_out"}', 401))).toBeNull();
	expect(server.reachable).toBe(true);
	await expect(api.me(answer('<!doctype html>'))).rejects.toMatchObject(offline);
	expect(server.reachable).toBe(false);
	await api.me(answer('{"id":"u","nickname":"Eva","email":null}'));
	expect(server.reachable).toBe(true);
	const broken = (async () => Promise.reject(new TypeError())) as typeof fetch;
	await expect(api.me(broken)).rejects.toMatchObject(offline);
	expect(server.reachable).toBe(false);
});
