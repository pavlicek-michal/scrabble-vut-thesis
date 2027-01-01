import { expect, it } from 'vitest';
import { gameTitle } from './text.ts';
import type { Game } from './types.ts';

it('the title of a tab tells which game it is', () => {
	const title = (game: Partial<Game>) =>
		gameTitle({
			difficulty: null,
			league: null,
			result: null,
			yourTurn: true,
			opponent: { nickname: 'Jan', score: 0 },
			...game
		} as Game);
	const league = { id: 'l', name: 'Rodina' };
	expect(title({})).toBe('Jan: jsi na tahu – Slovosled');
	expect(title({ yourTurn: false, league })).toBe('Jan (Rodina) – Slovosled');
	expect(title({ league })).toBe('Jan: jsi na tahu (Rodina) – Slovosled');
	expect(title({ result: { outcome: 'won' } as Game['result'] })).toBe('Jan: výhra – Slovosled');
	const opponent = { nickname: null, score: 0 };
	expect(title({ difficulty: 0, opponent })).toBe('Počítač (střední) – Slovosled');
});
