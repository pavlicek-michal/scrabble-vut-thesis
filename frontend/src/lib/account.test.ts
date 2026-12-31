import { expect, test } from 'vitest';
import { registration, returnPath } from './account.ts';

test('signing in leads back, but never to another site', () => {
	const back = (path: string) => returnPath(new URL(path, 'https://example.com'));
	expect(back(registration('/pozvanka/abc?a=1'))).toBe('/pozvanka/abc?a=1');
	expect(back('/registrace')).toBe('/');
	for (const bad of [
		'https://evil.com/a',
		'//evil.com',
		'/\\evil.com',
		'javascript:alert(1)',
		'//'
	]) {
		expect(back(registration(bad)), bad).toBe('/');
	}
});
