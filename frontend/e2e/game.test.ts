import {
	expect,
	test,
	type Browser,
	type BrowserContextOptions,
	type Locator,
	type Page,
	type WebSocketRoute
} from '@playwright/test';
import type { Game } from '../src/lib/types.ts';

let counter = 0;

/** Registers a new user in a separate browser profile. */
async function signUp(
	browser: Browser,
	options: BrowserContextOptions = {}
): Promise<{ page: Page; nickname: string }> {
	const page = await (await browser.newContext(options)).newPage();
	page.on('pageerror', (error) => {
		throw error;
	});
	const nickname = `hrac${process.pid}x${counter++}`;
	await page.goto('/registrace');
	await register(page, nickname);
	return { page, nickname };
}

async function register(page: Page, nickname: string) {
	await page.getByLabel('Přezdívka').fill(nickname);
	await page.getByLabel('E-mail').fill(`${nickname}@example.com`);
	await page.getByLabel('Heslo').fill('test-heslo');
	await page.getByRole('button', { name: 'Založit účet' }).click();
	await expect(account(page)).toHaveText(nickname);
}

const PHONE = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true };

const account = (page: Page) => page.locator('.nickname');
const gameId = (page: Page) => page.url().split('/').at(-1)!;
const state = async (page: Page): Promise<Game> =>
	(await page.request.get(`/api/games/${gameId(page)}`)).json();
const square = (page: Page, row: number, col: number) =>
	page.locator(`[data-square="${row * 15 + col}"]`);
const rackTiles = (page: Page) => page.locator('[data-rack-tile]');
const history = (page: Page) => page.locator('.move');

async function drag(page: Page, from: Locator, to: Locator) {
	const [a, b] = [(await from.boundingBox())!, (await to.boundingBox())!];
	await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
	await page.mouse.down();
	await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 5 });
	await page.mouse.up();
}

async function startComputerGame(page: Page, level: string) {
	await page.goto('/');
	await page.getByRole('button', { name: level }).click();
	await page.waitForURL('/hra/*');
	await expect(rackTiles(page)).toHaveCount(7);
}

async function pass(page: Page) {
	await more(page, 'Vynechat tah');
	await page.getByRole('dialog').getByRole('button', { name: 'Vynechat tah' }).click();
}

/** The buttons that aren't needed often. */
async function more(page: Page, name: string) {
	await page.getByRole('button', { name: 'Další' }).click();
	await page.getByRole('dialog').getByRole('button', { name }).click();
}

test('signing in, out and wrong passwords', async ({ browser }) => {
	const { page, nickname } = await signUp(browser);
	await page.goto('/nastaveni');
	await page.getByRole('link', { name: 'Odhlásit se' }).hover();
	await page.waitForTimeout(300);
	await page.reload();
	await expect(account(page)).toHaveText(nickname); // hovering doesn't sign out

	await page.getByRole('link', { name: 'Odhlásit se' }).click();
	await expect(page.getByRole('link', { name: 'Přihlásit se' })).toBeVisible();
	await page.goto('/seznam-her');
	await page.waitForURL('/prihlaseni?zpet=%2Fseznam-her');

	await page.getByLabel('E-mail').fill(`${nickname}@example.com`);
	await page.getByLabel('Heslo').fill('spatne-heslo');
	await page.getByRole('button', { name: 'Přihlásit se' }).click();
	await expect(page.getByRole('alert')).toHaveText('Nesprávný e-mail nebo heslo.');
	await page.getByLabel('Heslo').fill('test-heslo');
	await page.getByRole('button', { name: 'Přihlásit se' }).click();
	await expect(account(page)).toHaveText(nickname);
});

test('nobody plays without an account', async ({ browser }) => {
	const page = await (await browser.newContext()).newPage();
	await page.goto('/');
	await page.getByRole('link', { name: 'Založit účet' }).click();
	await page.waitForURL('/registrace');
	await register(page, `novy${process.pid}`);
	await page.waitForURL('/');
	await startComputerGame(page, 'Střední');
	const game = gameId(page);

	const visitor = await (await browser.newContext()).newPage();
	for (const path of ['/hledani-hry', `/hra/${game}`]) {
		await visitor.goto(path);
		await visitor.waitForURL(`/prihlaseni?zpet=${encodeURIComponent(path)}`);
	}
	const answer = await visitor.request.post('/api/games', { data: { difficulty: 0 } });
	expect(answer.status()).toBe(401);
	expect((await visitor.request.post('/api/guest')).ok()).toBe(false);
	// signing in leads to the page they wanted
	await visitor.getByLabel('E-mail').fill(`novy${process.pid}@example.com`);
	await visitor.getByLabel('Heslo').fill('test-heslo');
	await visitor.getByRole('button', { name: 'Přihlásit se' }).click();
	await visitor.waitForURL(`/hra/${game}`);
});

const IPHONE =
	'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Mobile/15E148 Safari/604.1';

test('an invitation leads through the installation, account and notifications @chromium', async ({
	browser
}) => {
	const { page, nickname } = await signUp(browser);
	await page.goto('/');
	await page.getByRole('button', { name: 'Pozvat kamaráda' }).click();
	const link = await page.getByLabel('Odkaz na hru').inputValue();
	const code = link.split('/').at(-1);

	const safari = await (await browser.newContext({ ...PHONE, userAgent: IPHONE })).newPage();
	await safari.goto(link);
	await expect(safari.getByText('Přidat na plochu')).toBeVisible();
	// the installed app opens the invitation
	const href = await safari.locator('link[rel=manifest]').getAttribute('href');
	const response = await safari.request.get(href!);
	expect(response.headers()['content-type']).toBe('application/manifest+json');
	const manifest = await response.json();
	expect(manifest).toMatchObject({ id: '/', start_url: `/?pozvanka=${code}` });
	await safari.getByRole('button', { name: 'Pokračovat bez aplikace' }).tap();
	await expect(safari.getByRole('main').getByRole('link', { name: 'Založit účet' })).toBeVisible();

	const context = await browser.newContext(PHONE);
	await context.grantPermissions(['notifications']);
	await context.addInitScript(() => {
		// a pretended installed app, the real service of the browser isn't used
		const real = window.matchMedia.bind(window);
		window.matchMedia = (query) =>
			query.includes('standalone') ? ({ matches: true } as MediaQueryList) : real(query);
		const allowed = () => localStorage.getItem('allowed') !== null;
		Object.defineProperty(Notification, 'permission', {
			get: () => (allowed() ? 'granted' : 'default')
		});
		Notification.requestPermission = async () => {
			localStorage.setItem('allowed', '1');
			return 'granted';
		};
		const subscription = {
			endpoint: `https://fcm.googleapis.com/fcm/send/test`,
			unsubscribe: async () => true,
			toJSON: () => ({
				endpoint: subscription.endpoint,
				keys: {
					p256dh:
						'BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4',
					auth: 'BTBZMqHH6r4Tts7J_aSIgg'
				}
			})
		};
		PushManager.prototype.subscribe = async () => subscription as unknown as PushSubscription;
		PushManager.prototype.getSubscription = async () =>
			allowed() ? (subscription as unknown as PushSubscription) : null;
	});
	const app = await context.newPage();
	await app.goto(manifest.start_url);
	await app.waitForURL(`/pozvanka/${code}`);
	await app.getByRole('main').getByRole('link', { name: 'Založit účet' }).tap();
	await register(app, `${nickname}ap`);
	const subscribed = app.waitForResponse(
		(r) => r.url().endsWith('/api/push') && r.status() === 200
	);
	await app.getByRole('button', { name: 'Zapnout upozornění a hrát' }).tap();
	await subscribed;
	await app.waitForURL('/hra/*');

	// next time the app opens the main page
	await app.goto(manifest.start_url);
	await expect(app.locator('.running a')).toHaveCount(1);
	await expect(app.getByRole('button', { name: 'Zapnout upozornění' })).toHaveCount(0);

	// and they can be turned off
	await app.goto('/nastaveni');
	const toggle = app.getByLabel('Upozornění na tomhle zařízení');
	await expect(toggle).toBeChecked();
	const stopped = app.waitForResponse((r) => r.url().endsWith('/api/push/stop'));
	await toggle.uncheck();
	expect((await stopped).status()).toBe(200);
	await app.reload();
	await expect(toggle).not.toBeChecked();
});

test('the player learns what happened to the question about notifications @chromium', async ({
	browser
}) => {
	const { page } = await signUp(browser);
	await page.addInitScript(() => {
		let answer: (permission: NotificationPermission) => void;
		Object.defineProperty(Notification, 'permission', { get: () => 'default' });
		Notification.requestPermission = () => new Promise((resolve) => (answer = resolve));
		Object.assign(window, { answer: (value: NotificationPermission) => answer(value) });
	});
	const answer = (value: string) =>
		page.evaluate(
			(value) => (window as unknown as { answer(v: string): void }).answer(value),
			value
		);
	await page.goto('/');
	const button = page.getByRole('button', { name: 'Zapnout upozornění' });
	await button.click();
	// some browsers show only a small bell
	await expect(page.getByText('klikni na zvoneček')).toBeVisible();
	await answer('default');
	await expect(page.getByText('Prohlížeč upozornění nepovolil')).toBeVisible();
	await button.click();
	await answer('denied');
	await expect(page.getByText('Prohlížeč má upozornění zakázaná')).toBeVisible();
	await expect(button).toHaveCount(0);
});

test('an older move shows the board of that time with the bonuses', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, hasWord);
	await square(page, 7, 7).click();
	await page.keyboard.type('ano');
	await playAno(page);
	const { moves } = await state(page);
	const play = moves.find((move) => move.mine && move.type === 'play');
	const number = moves.indexOf(play!) + 1;
	await history(page).filter({ hasText: 'ANO' }).getByRole('button').click();
	const word = page.locator('[data-square] .letter.new');
	await expect(word).toHaveCount(3);
	// the answer of the computer isn't there yet
	await expect(page.locator('[data-square] .letter')).toHaveCount(3);
	await expect(page.getByText(`Tah ${number} z ${moves.length}`)).toBeVisible();
	await page.keyboard.press('ArrowRight');
	await expect(page.getByText(`Tah ${number + 1} z ${moves.length}`)).toBeVisible();
	await page.getByRole('button', { name: 'Zpět do hry' }).click();
	await expect(page.getByText(/^Tah \d+ z/)).toHaveCount(0);
	await expect(rackTiles(page)).toHaveCount(7);
});

test('words can be put aside and compared', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, hasWord);
	const save = page.getByRole('button', { name: 'Uložit' });
	const saved = page.getByRole('button', { name: /^(ANO|NA|ON) \d+$/ });
	await expect(save).toBeDisabled();
	for (const word of ['na', 'ano']) {
		await square(page, 7, 7).click();
		await page.keyboard.type(word);
		await expect(page.locator('.badge.right')).toBeVisible();
		await save.click();
		await expect(laid(page)).toHaveCount(0);
	}
	// the best one is the first, also after the page is opened again
	await expect(saved).toHaveText([/ANO/, /NA/]);
	await page.reload();
	await expect(saved).toHaveText([/ANO/, /NA/]);
	await saved.nth(1).click();
	await expect(laid(page)).toHaveCount(2);
	await page.getByRole('button', { name: 'Zahodit NA' }).click();
	await expect(saved).toHaveCount(1);
	await saved.first().click();
	await playAno(page);
	// the letters are gone
	if (!hasWord((await state(page)).rack)) await expect(saved).toHaveCount(0);
});

test('words can be put aside on a phone', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await dealUntil(page, hasWord);
	const tile = (letter: string) => rackTiles(page).filter({ hasText: letter }).first();
	await square(page, 7, 7).tap();
	await tile('N').tap();
	await tile('A').tap();
	await page.getByRole('button', { name: 'Uložit' }).tap();
	await expect(laid(page)).toHaveCount(0);
	await expect(page.getByText('NA za 4 čeká pod deskou.')).toBeVisible();
	await page.getByRole('button', { name: /^NA \d+$/ }).tap();
	await expect(laid(page)).toHaveCount(2);
	await expect(square(page, 7, 7)).toBeInViewport({ ratio: 1 });
});

test('a dragged tile never gets stuck', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, (rack) => !rack.includes('*'));
	const ghost = page.locator('[data-ghost]');
	const grab = async () => {
		const box = (await rackTiles(page).nth(5).boundingBox())!;
		await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
		await page.mouse.down();
		await page.mouse.move(box.x + 60, box.y + 130, { steps: 4 });
		await expect(ghost).toHaveCount(1);
	};

	// the browser stops sending events to the tile
	await page.evaluate(() =>
		addEventListener('pointerdown', (event) => {
			const tile = (event.target as Element).closest('[data-tile]');
			setTimeout(() => tile?.releasePointerCapture(event.pointerId));
		})
	);
	await grab();
	const target = (await square(page, 7, 7).boundingBox())!;
	await page.mouse.move(target.x + 20, target.y + 20, { steps: 4 });
	await page.mouse.up();
	await expect(ghost).toHaveCount(0);
	await expect(laid(page)).toHaveCount(1);
	await page.keyboard.press('Escape');
	await expect(rackTiles(page)).toHaveCount(7);
	await expect(page.locator('[data-moving]')).toHaveCount(0);

	// the button was released where the page couldn't see it
	await grab();
	await page.evaluate(() =>
		addEventListener('pointerup', (event) => event.stopImmediatePropagation(), {
			capture: true,
			once: true
		})
	);
	await page.mouse.up();
	await page.mouse.move(300, 300);
	await expect(ghost).toHaveCount(0);
	await expect(rackTiles(page)).toHaveCount(7);
	await expect(laid(page)).toHaveCount(0);
});

test('settings', async ({ browser }) => {
	const { page, nickname } = await signUp(browser);
	await page.goto('/nastaveni');
	const scheme = () => page.evaluate(() => getComputedStyle(document.documentElement).colorScheme);
	await page.getByLabel('Tmavý').check();
	expect(await scheme()).toBe('dark');
	await page.reload();
	expect(await scheme()).toBe('dark');

	await page.getByLabel('Přezdívka').fill(`${nickname}b`);
	await page.getByRole('button', { name: 'Změnit přezdívku' }).click();
	await expect(account(page)).toHaveText(`${nickname}b`);

	const change = async (current: string) => {
		if (!(await page.getByLabel('Současné heslo').isVisible())) {
			await page.getByText('Změna hesla').click();
		}
		await page.getByLabel('Současné heslo').fill(current);
		await page.getByLabel('Nové heslo').fill('nove-heslo');
		await page.getByRole('button', { name: 'Změnit heslo' }).click();
	};
	await change('spatne');
	await expect(page.getByText('Nesprávný e-mail nebo heslo.')).toBeVisible();
	await change('test-heslo');
	await expect(page.getByText('Heslo je změněné.')).toBeVisible();
	const login = (password: string) =>
		page.request.post('/api/login', { data: { email: `${nickname}@example.com`, password } });
	expect((await login('test-heslo')).status()).toBe(401);
	expect((await login('nove-heslo')).status()).toBe(200);
});

test('the weakest computer plays small words', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Nejlehčí');
	for (let turn = 1; turn <= 3; turn++) {
		await expect(page.getByRole('button', { name: 'Vyměnit' })).toBeEnabled();
		await pass(page);
		await expect(history(page)).toHaveCount(2 * turn);
	}
	const { moves, opponent } = await state(page);
	expect(moves.some((move) => !move.mine && move.type === 'play')).toBe(true);
	expect(opponent.score).toBeLessThan(75);
});

test('a game against the computer', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Těžký');
	await expect(page.getByRole('button', { name: 'Zahrát' })).toBeDisabled();

	// exchange three letters, the computer answers
	await page.getByRole('button', { name: 'Vyměnit' }).click();
	const dialog = page.getByRole('dialog');
	for (const index of [0, 2, 4]) await dialog.locator('.letters button').nth(index).click();
	await dialog.getByRole('button', { name: 'Vyměnit 3 písmena' }).click();
	await expect(history(page)).toHaveCount(2);
	await expect(rackTiles(page)).toHaveCount(7);
	const afterExchange = await state(page);
	expect(afterExchange.moves[0]).toMatchObject({ type: 'exchange', count: 3 });
	expect(afterExchange.rack.length + afterExchange.unseen.length).toBe(
		100 - (afterExchange.moves[1]?.type === 'play' ? afterExchange.moves[1].tiles.length : 0)
	);

	// a tile can be laid, moved to another square and taken back by a tap
	const spot = (await freeSquares(page))[0]!;
	await drag(page, rackTiles(page).first(), square(page, 0, 0));
	await expect(square(page, 0, 0).locator('.letter')).toBeVisible();
	if (await dialog.isVisible()) await dialog.locator('.letters button').first().click();
	await expect(rackTiles(page)).toHaveCount(6);
	await drag(page, square(page, 0, 0).locator('.draggable'), square(page, spot.row, spot.col));
	await expect(square(page, 0, 0).locator('.letter')).toHaveCount(0);
	await square(page, spot.row, spot.col).locator('.draggable').click();
	await expect(rackTiles(page)).toHaveCount(7);

	// everything is still there after a reload
	await page.reload();
	await expect(history(page)).toHaveCount(2);

	// giving up ends the game and opens the analysis
	await more(page, 'Vzdát hru');
	await dialog.getByRole('button', { name: 'Vzdát hru' }).click();
	await expect(dialog.getByText('Prohra')).toBeVisible();
	await dialog.getByRole('button', { name: 'Rozebrat hru' }).click();
	await page.waitForURL('/analyza-hry/*');
	await expect(page.locator('#current-move')).toHaveText('Konec hry');
	await expect(page.locator('.statistics')).toContainText('0 z');
	await page.getByRole('button', { name: 'Projít hru' }).click();
	await expect(page.locator('#current-move')).toHaveText('Tah 1 z 3');
	// some racks have only exchanges to offer, which lay nothing on the board
	const words = page.locator('.table tbody tr').filter({ hasNotText: 'výměna' });
	await expect(page.locator('.table tbody tr').first()).toBeVisible();
	if (await words.count()) {
		await words.first().click();
		await expect(page.locator('.letter.try').first()).toBeVisible();
	}
	await page.keyboard.press('ArrowRight');
	await expect(page.locator('#current-move')).toHaveText('Tah 2 z 3');
	await expect(page.locator('.judgement')).toContainText('nejlepší tah');
	await page.getByRole('button', { name: 'Přehled hry' }).click();
	await expect(page.locator('#current-move')).toHaveText('Konec hry');

	await page.goto('/seznam-her');
	await expect(page.locator('li')).toHaveCount(1);
	await expect(page.locator('li')).toContainText('Prohra');
});

async function freeSquares(page: Page) {
	const taken = new Set(
		(await state(page)).moves.flatMap((move) =>
			move.type === 'play' ? move.tiles.map((tile) => tile.row * 15 + tile.col) : []
		)
	);
	return Array.from({ length: 225 }, (_, i) => ({
		row: Math.floor(i / 15),
		col: i % 15,
		i
	})).filter(({ i }) => i > 0 && !taken.has(i));
}

const WORD = [...'ANO'];
const hasWord = (rack: string) => WORD.every((letter) => rack.includes(letter));
test('letters on the rack make room for a dragged one', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Střední');
	const ids = () =>
		rackTiles(page).evaluateAll((tiles) => tiles.map((tile) => tile.dataset.rackTile));
	const before = await ids();
	const places = await rackTiles(page).evaluateAll((tiles) =>
		tiles.map((tile) => tile.getBoundingClientRect().x)
	);
	const tile = (index: number) => page.locator(`[data-rack-tile="${before[index]}"]`);
	const x = async (index: number) => Math.round((await tile(index).boundingBox())!.x);
	const box = (await tile(0).boundingBox())!;
	const y = box.y + box.height / 2;

	await page.mouse.move(box.x + box.width / 2, y);
	await page.mouse.down();
	await page.mouse.move(places[3]! + box.width / 2, y, { steps: 5 });
	for (const index of [1, 2, 3]) {
		await expect.poll(() => x(index)).toBeCloseTo(places[index - 1]!, -0.5);
	}
	expect(await x(4)).toBeCloseTo(places[4]!, -0.5);
	await page.mouse.up();
	const after = [1, 2, 3, 0, 4, 5, 6].map((index) => before[index]);
	expect(await ids()).toEqual(after);
	await expect.poll(() => x(0)).toBeCloseTo(places[3]!, -0.5);

	// dropped away from the rack and the board it returns to its place
	await drag(page, tile(0), page.getByTestId('score-opponent'));
	expect(await ids()).toEqual(after);
	await expect.poll(() => x(0)).toBeCloseTo(places[3]!, -0.5);
});

const laid = (page: Page) => page.locator('[data-square] .letter.try');

/** Starts games until one has suitable letters, and opens it. */
async function dealUntil(page: Page, suitable: (rack: string) => boolean) {
	for (let i = 0; i < 1500; i++) {
		const response = await page.request.post('/api/games', { data: { difficulty: 1 } });
		const game: Game = await response.json();
		if (!suitable(game.rack)) continue;
		await page.goto(`/hra/${game.id}`);
		await expect(rackTiles(page)).toHaveCount(7);
		return;
	}
	throw new Error('no suitable rack');
}

test('laying a word by dragging tiles', async ({ browser }) => {
	const { page } = await signUp(browser);

	await dealUntil(page, hasWord);

	for (const [index, letter] of WORD.entries()) {
		const tile = rackTiles(page).filter({ hasText: letter }).first();
		await drag(page, tile, square(page, 7, 6 + index));
	}
	await playAno(page);
});

/** ANO is laid across the centre of the board, plays it. */
async function playAno(page: Page) {
	await expect(laid(page)).toHaveCount(WORD.length);
	await expect(page.locator('.badge.right')).toHaveText('6');
	await page.getByRole('button', { name: 'Zahrát za 6' }).click();
	await expect(history(page)).toHaveCount(2);
	await expect(page.getByTestId('score-me')).toHaveText('6');
	await expect(rackTiles(page)).toHaveCount(7);
	const { moves } = await state(page);
	expect(moves[0]).toMatchObject({ type: 'play', word: 'ANO', points: 6, mine: true });
}

test('typing a word on the keyboard', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, hasWord);
	await square(page, 6, 7).click();
	await square(page, 6, 7).click(); // turns the direction
	await expect(page.locator('.cursor.vertical')).toBeVisible();
	await page.keyboard.type('an');
	await expect(laid(page)).toHaveCount(2);
	await page.keyboard.press('Backspace');
	await expect(laid(page)).toHaveCount(1);
	await page.keyboard.press('Escape');
	await expect(laid(page)).toHaveCount(0);
	await square(page, 6, 7).click();
	if (await page.locator('.cursor.horizontal').isVisible()) await page.keyboard.press(' ');
	await page.keyboard.type('ano');
	await expect(laid(page)).toHaveCount(3);
	await page.keyboard.press('Enter');
	await expect(history(page)).toHaveCount(2);
	const { moves } = await state(page);
	expect(moves[0]).toMatchObject({ type: 'play', word: 'ANO', direction: 'vertical' });
});

test('laying a word by tapping', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, hasWord);
	const tile = (letter: string) => rackTiles(page).filter({ hasText: letter }).first();
	// first a tile and then the square
	await tile('A').click();
	await square(page, 7, 6).click();
	await expect(laid(page)).toHaveCount(1);
	// first the square and then the tiles
	await square(page, 7, 7).click();
	await tile('N').click();
	await tile('O').click();
	await playAno(page);
});

test('an unknown word is refused and the tiles stay', async ({ browser }) => {
	const { page } = await signUp(browser);
	// no word has only consonants like these
	await dealUntil(
		page,
		(rack) => [...rack].filter((l) => 'BCDFGHJKMNPTVXZ'.includes(l)).length > 3
	);
	const consonants = rackTiles(page).filter({ hasText: /[BCDFGHJKMNPTVXZ]/ });
	for (let i = 0; i < 4; i++) await drag(page, consonants.first(), square(page, 7, 5 + i));
	// it is known without trying to play it
	await expect(page.getByRole('status').getByText('ve slovníku')).toBeVisible();
	await expect(page.locator('.board .frame')).toHaveCount(1);
	await expect(page.getByRole('button', { name: 'Zahrát' })).toBeDisabled();
	await expect(laid(page)).toHaveCount(4);
	await expect(history(page)).toHaveCount(0);

	// under the mouse the tile stays in the red frame
	const last = square(page, 7, 8);
	await last.hover();
	await expect(last.locator('[data-tile]')).toHaveCSS('translate', 'none');
	await page.screenshot({ path: test.info().outputPath('hover.png') });
	// in the hand nothing is said about the word, back on its square it is wrong again
	const box = (await last.boundingBox())!;
	await page.mouse.down();
	await page.mouse.move(box.x + box.width / 2, box.y + box.height * 3, { steps: 5 });
	await expect(page.locator('.board .frame, .badge')).toHaveCount(0);
	await expect(page.getByText('ve slovníku')).toHaveCount(0);
	await page.screenshot({ path: test.info().outputPath('held.png') });
	await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 5 });
	await page.mouse.up();
	await expect(page.locator('.board .frame')).toHaveCount(1);
});

for (const [name, options] of [
	['a computer', {}],
	['a phone', PHONE]
] as const) {
	test(`every wrong word has its own frame on ${name}`, async ({ browser }) => {
		const { page } = await signUp(browser, options);
		await dealUntil(page, hasWord);
		const tile = (letter: string) => rackTiles(page).filter({ hasText: letter }).first();
		await square(page, 7, 7).click();
		for (const letter of 'ANO') await tile(letter).click();
		await playAno(page);
		await expect.poll(async () => (await state(page)).yourTurn).toBe(true);

		let words: string[] = [];
		await page.route('**/api/words', async (route) => {
			words = route.request().postDataJSON().words;
			await route.fulfill({ json: words });
		});
		const taken = new Set(
			(await state(page)).moves.flatMap((move) =>
				move.type === 'play' ? move.tiles.map(({ row, col }) => row * 15 + col) : []
			)
		);
		// two letters next to each other, the first one under a played letter
		const start = [...taken]
			.map((key) => key + 15)
			.find((key) => key < 225 && key % 15 < 14 && !taken.has(key) && !taken.has(key + 1))!;
		const letters = rackTiles(page).filter({ hasNotText: '*' });
		await page.locator(`[data-square="${start}"]`).click();
		for (let i = 0; i < 2; i++) await letters.first().click();
		const frames = page.locator('.board .frame');
		await expect.poll(() => words.length).toBeGreaterThan(1);
		await expect(frames).toHaveCount(words.length);
		// each goes exactly around the letters of its word
		const size = (await page.locator(`[data-square="${start}"]`).boundingBox())!.width;
		const boxes = await frames.evaluateAll((all) =>
			all.map((frame) => {
				const { width, height } = frame.getBoundingClientRect();
				return [Math.max(width, height), Math.min(width, height)] as const;
			})
		);
		const lengths = boxes.map(([long]) => Math.floor(long / size)).sort();
		expect(lengths).toEqual(words.map((word) => word.length).sort());
		for (const [, short] of boxes) expect(short / size).toBeLessThan(1.3);
		await page.screenshot({ path: test.info().outputPath('frames.png') });
	});
}

/** Pretends that the app was in the background for a while. */
async function wake(page: Page) {
	await page.evaluate(async () => {
		const set = (hidden: boolean) => {
			Object.defineProperty(document, 'hidden', { value: hidden, configurable: true });
			document.dispatchEvent(new Event('visibilitychange'));
		};
		set(true);
		await new Promise((resolve) => setTimeout(resolve, 3100));
		set(false);
	});
}

test('a woken phone shows what happened in the meantime', async ({ browser }) => {
	const { page } = await signUp(browser);
	// connections that stay open but bring only the first message, like after a long sleep
	let dead = true;
	await page.routeWebSocket(/\/live/, (socket) => {
		const server = socket.connectToServer();
		let first = true;
		const deaf = dead;
		server.onMessage((message) => {
			if (!deaf || first) socket.send(message);
			first = false;
		});
	});
	await startComputerGame(page, 'Nejlehčí');
	const second = await page.context().newPage();
	await second.goto(page.url());
	await expect(rackTiles(second)).toHaveCount(7);
	dead = false;
	await pass(second);
	await expect(history(second)).toHaveCount(2);
	await expect(history(page)).toHaveCount(0);
	await wake(page);
	await expect(history(page)).toHaveCount(2, { timeout: 3000 });

	// the main page too
	const id = gameId(page);
	await second.goto('/');
	await expect(second.locator('.running')).toContainText('Jsi na tahu');
	await page.request.post(`/api/games/${id}/moves`, { data: { type: 'resign' } });
	await wake(second);
	await expect(second.locator('.running')).toHaveCount(0, { timeout: 3000 });

	// a game that ended elsewhere says how, but only once
	await page.reload();
	await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('a move whose answer got lost is played once', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Nejlehčí');
	await page.route('**/moves', async (route) => {
		await route.fetch();
		// and no answer ever
	});
	await pass(page);
	await expect(history(page)).toHaveCount(2);
	await expect(page.getByRole('button', { name: 'Vyměnit' })).toBeEnabled();
	// the same request again
	const again = await page.request.post(`/api/games/${gameId(page)}/moves`, {
		data: { type: 'pass', after: 0 }
	});
	expect(again.status()).toBe(409);
	expect((await state(page)).moves).toHaveLength(2);
});

test('a game opens by itself when the server comes back', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Nejlehčí');
	const address = page.url();
	await page.route('**/api/**', (route) => route.abort());
	await page.goto(address);
	await expect(page.getByRole('button', { name: 'Zkusit znovu' })).toBeVisible();
	await page.unroute('**/api/**');
	await expect(rackTiles(page)).toHaveCount(7, { timeout: 15_000 });
});

test('laid letters wait also after the app was closed', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, (rack) => !rack.includes('*'));
	await drag(page, rackTiles(page).first(), square(page, 7, 7));
	await expect(rackTiles(page)).toHaveCount(6);
	const again = await page.context().newPage();
	const address = page.url();
	await page.close();
	await again.goto(address);
	await expect(square(again, 7, 7).locator('.letter')).toBeVisible();
	await expect(rackTiles(again)).toHaveCount(6);
	// nothing stays for the next person at the same device
	await again.goto('/odhlasit');
	await again.waitForURL('/');
	await expect(again.getByRole('link', { name: 'Přihlásit se' })).toBeVisible();
	const left = await again.evaluate(() =>
		Object.keys(localStorage).filter((name) => name.startsWith('tiles-'))
	);
	expect(left).toEqual([]);
});

test('a phone shows the judged move next to the board', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	// with these letters it is a mistake to skip a turn
	await dealUntil(page, hasWord);
	for (let turn = 1; turn <= 2; turn++) {
		await expect(page.getByRole('button', { name: 'Vyměnit' })).toBeEnabled();
		await pass(page);
		await expect(history(page)).toHaveCount(2 * turn);
	}
	await page.request.post(`/api/games/${gameId(page)}/moves`, { data: { type: 'resign' } });
	await page.goto(`/analyza-hry/${gameId(page)}`);
	const moment = page.locator('.moments:not(.missed) .moment').first();
	await expect(moment).toBeVisible({ timeout: 40_000 });
	await expect(moment).toContainText(/výhra \d+ → \d+|nic nezměnilo/);
	await moment.tap();
	await page.waitForTimeout(700);
	await expect(page.locator('.option.could')).toBeInViewport({ ratio: 1 });
	await expect(square(page, 7, 7)).toBeInViewport({ ratio: 1 });
	await page.locator('.option.could').tap();
	await page.screenshot({ path: '../target/analysis.png' });
	await page.getByRole('button', { name: 'Přehled hry' }).tap();
	await page.screenshot({ path: '../target/overview.png', fullPage: true });
	await page.getByRole('button', { name: 'Hrát znovu' }).tap();
	await page.waitForURL('/hra/*');
	await expect(rackTiles(page)).toHaveCount(7);
});

test('a joker asks for its letter', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, (rack) => rack.includes('*'));
	const joker = rackTiles(page).filter({ hasText: '*' }).first();
	const dialog = page.getByRole('dialog');

	await drag(page, joker, square(page, 7, 7));
	await expect(dialog).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	await expect(rackTiles(page)).toHaveCount(7);

	await drag(page, joker, square(page, 7, 7));
	await dialog.getByRole('button', { name: 'Ž', exact: true }).click();
	await expect(square(page, 7, 7)).toContainText('Ž');
	// it keeps the letter when moved
	await drag(page, square(page, 7, 7).locator('.draggable'), square(page, 7, 8));
	await expect(square(page, 7, 8)).toContainText('Ž');
	await expect(dialog).toBeHidden();
});

/** Drags by a finger. The tile is held above it. */
async function touchDrag(page: Page, from: Locator, to: Locator, holdFor = 0) {
	const touch = await page.context().newCDPSession(page);
	const [a, b] = [(await from.boundingBox())!, (await to.boundingBox())!];
	const at = (x: number, y: number) => ({ touchPoints: [{ x, y }] });
	const [x, y] = [a.x + a.width / 2, a.y + a.height / 2];
	const [toX, toY] = [b.x + b.width / 2, b.y + b.height / 2 + 60];
	await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', ...at(x, y) });
	for (const part of [0.2, 0.5, 0.8, 1]) {
		await touch.send('Input.dispatchTouchEvent', {
			type: 'touchMove',
			...at(x + (toX - x) * part, y + (toY - y) * part)
		});
	}
	await page.waitForTimeout(holdFor);
	await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
}

const squareWidth = async (page: Page) => (await square(page, 7, 7).boundingBox())!.width;
const wholeBoard = (page: Page) => page.getByRole('button', { name: 'Ukázat celou desku' });

for (const [name, holdFor] of [
	['quickly', 0],
	['with a rest above the board', 600]
] as const) {
	test(`a tile is dragged ${name} on a phone @chromium`, async ({ browser }) => {
		const { page } = await signUp(browser, PHONE);
		await dealUntil(page, (rack) => !rack.includes('*'));
		await touchDrag(page, rackTiles(page).first(), square(page, 7, 7), holdFor);
		await expect(square(page, 7, 7).locator('.letter')).toBeVisible();
		await expect(rackTiles(page)).toHaveCount(6);
		await expect(page.locator('[data-ghost]')).toHaveCount(0);

		// the enlarged board makes corrections easy
		await expect(wholeBoard(page)).toBeVisible();
		await page.waitForTimeout(600);
		await touchDrag(page, square(page, 7, 7).locator('.draggable'), square(page, 6, 8));
		await expect(square(page, 6, 8).locator('.letter')).toBeVisible();
		await page.waitForTimeout(600);
		await touchDrag(page, square(page, 6, 8).locator('.draggable'), rackTiles(page).first());
		await expect(rackTiles(page)).toHaveCount(7);
		// the page isn't wider than the screen
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
			390
		);
	});
}

test('a tile above the board is seen on its square, not under the finger @chromium', async ({
	browser
}) => {
	const { page } = await signUp(browser, PHONE);
	await dealUntil(page, (rack) => !rack.includes('*'));
	const touch = await page.context().newCDPSession(page);
	const send = (type: 'touchStart' | 'touchMove', x: number, y: number) =>
		touch.send('Input.dispatchTouchEvent', { type, touchPoints: [{ x, y }] });
	const from = (await rackTiles(page).first().boundingBox())!;
	const ghost = page.locator('[data-ghost]');
	await send('touchStart', from.x + 20, from.y + 20);
	// also in the last row, where the finger is close to the rack
	for (const [row, col] of [
		[14, 3],
		[7, 7]
	] as const) {
		const box = (await square(page, row, col).boundingBox())!;
		const finger = box.y + box.height / 2 + 60;
		await send('touchMove', box.x + box.width / 2 - 3, finger);
		await send('touchMove', box.x + box.width / 2 + 3, finger);
		const seen = (await ghost.boundingBox())!;
		expect(Math.abs(seen.x - box.x)).toBeLessThan(1);
		expect(Math.abs(seen.y - box.y)).toBeLessThan(1);
		expect(finger - seen.y - seen.height).toBeGreaterThan(30);
	}
	// and when the board gets bigger under it
	await expect(wholeBoard(page)).toBeVisible();
	await page.waitForTimeout(500);
	const seen = (await ghost.boundingBox())!;
	expect(seen.width).toBeGreaterThan(40);
	await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
	const laid = page.locator('[data-square]:has(.draggable)');
	const box = (await laid.boundingBox())!;
	expect(Math.abs(seen.x - box.x) + Math.abs(seen.y - box.y)).toBeLessThan(2);
});

test('a finger slides over the chart of a game @chromium', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await startComputerGame(page, 'Nejlehčí');
	await pass(page);
	await expect(history(page)).toHaveCount(2);
	await page.request.post(`/api/games/${gameId(page)}/moves`, { data: { type: 'resign' } });
	await page.goto(`/analyza-hry/${gameId(page)}`);
	const chart = page.locator('.chart svg');
	await chart.scrollIntoViewIfNeeded();
	const box = (await chart.boundingBox())!;
	const touch = await page.context().newCDPSession(page);
	const send = (type: 'touchStart' | 'touchMove', part: number, down = 0) =>
		touch.send('Input.dispatchTouchEvent', {
			type,
			touchPoints: [{ x: box.x + box.width * part, y: box.y + box.height / 2 + down }]
		});
	const tip = page.locator('.tip');
	await send('touchStart', 0.1);
	for (const part of [0.2, 0.35, 0.5]) await send('touchMove', part);
	// the finger may stray up and down, the page stays
	const scrolled = () => page.evaluate(() => scrollY);
	const before = await scrolled();
	for (const down of [-30, -90, -150, -60]) {
		await send('touchMove', 0.5, down);
		await expect(tip).toBeVisible();
	}
	expect(await scrolled()).toBe(before);
	// above the finger
	const seen = (await tip.boundingBox())!;
	expect(seen.y + seen.height).toBeLessThanOrEqual(box.y);
	expect(seen.x).toBeGreaterThanOrEqual(0);
	expect(seen.x + seen.width).toBeLessThanOrEqual(390);
	await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
	// it stays there to be read, nothing else moves
	await expect(tip).toBeVisible();
	expect((await chart.boundingBox())!).toEqual(box);
	// also while the page is scrolled, by a finger on the chart or elsewhere
	const swipe = async (x: number, y: number) => {
		await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
		for (const up of [0, 20, 60, 100, 140]) {
			await touch.send('Input.dispatchTouchEvent', {
				type: up ? 'touchMove' : 'touchStart',
				touchPoints: [{ x, y: y - up }]
			});
		}
		await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
		await expect.poll(scrolled).toBeGreaterThan(50);
		await page.waitForTimeout(300);
	};
	const text = await tip.innerText();
	await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
	const now = (await chart.boundingBox())!;
	await swipe(now.x + 60, Math.min(now.y + 60, 800));
	expect(await tip.innerText()).toBe(text);
	await swipe(200, 300);
	expect(await tip.innerText()).toBe(text);
	await tip.getByRole('button', { name: 'Zobrazit tah' }).tap();
	await expect(page.locator('#current-move')).toHaveText('Tah 2 z 3');
	await expect(tip).toHaveCount(0);
	// without a tooltip it only scrolls
	await page.waitForTimeout(600);
	await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
	const later = (await chart.boundingBox())!;
	await swipe(later.x + 60, Math.min(later.y + 60, 800));
	await expect(tip).toHaveCount(0);
});

test('the cursor can be removed on a phone', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await startComputerGame(page, 'Střední');
	const cursor = page.locator('.cursor');
	await square(page, 7, 7).tap();
	await expect(page.locator('.cursor.horizontal')).toBeVisible();
	await page.waitForTimeout(500);
	await square(page, 7, 7).tap();
	await expect(page.locator('.cursor.vertical')).toBeVisible();
	await square(page, 7, 7).tap();
	await expect(cursor).toHaveCount(0);
	// or by returning to the whole board
	await square(page, 7, 7).tap();
	await expect(cursor).toBeVisible();
	await wholeBoard(page).tap();
	await expect(cursor).toHaveCount(0);
});

test('double clicks and dragging select nothing', async ({ browser }) => {
	const { page } = await signUp(browser);
	const selected = () => page.evaluate(() => getSelection()!.toString());
	const pull = async (from: Locator) => {
		const box = (await from.boundingBox())!;
		await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
		await page.mouse.down();
		await page.mouse.move(box.x + box.width / 2 + 150, box.y + 200, { steps: 5 });
		expect(await selected()).toBe('');
		await page.mouse.up();
	};
	await pull(page.getByRole('link', { name: 'Moje hry' }));
	await expect(page).toHaveURL('/');
	await startComputerGame(page, 'Střední');
	const button = page.getByRole('button', { name: 'Další' });
	await pull(button);
	await page.locator('.status').first().dblclick();
	expect(await selected()).toBe('');
	await pull(page.locator('.status').first());
});

test('two quick taps do not enlarge the page on a phone @chromium', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	const touch = await page.context().newCDPSession(page);
	const doubleTap = async (target: Locator) => {
		const box = (await target.boundingBox())!;
		const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
		for (const tapCount of [1, 2]) {
			await touch.send('Input.synthesizeTapGesture', { x, y, tapCount, duration: 30 });
		}
		await page.waitForTimeout(400);
		expect(await page.evaluate(() => visualViewport!.scale)).toBe(1);
		expect(await page.evaluate(() => getSelection()!.toString())).toBe('');
	};
	await doubleTap(page.getByRole('heading').first());
	// typed text can still be selected
	await page.goto('/nastaveni');
	const select = await page
		.locator('input:not([type=radio], [type=checkbox])')
		.first()
		.evaluate((input) => getComputedStyle(input).userSelect);
	expect(select).toBe('text');
	await startComputerGame(page, 'Střední');
	await doubleTap(page.locator('.status').first());
	await doubleTap(rackTiles(page).first());
});

/** Moves two fingers, which are on a horizontal line, from one distance to another. */
async function pinch(page: Page, x: number, y: number, from: number, to: number) {
	const touch = await page.context().newCDPSession(page);
	const send = (type: string, distance: number) =>
		touch.send('Input.dispatchTouchEvent', {
			type: type as 'touchStart',
			touchPoints: [
				{ x: x - distance / 2, y, id: 0 },
				{ x: x + distance / 2, y, id: 1 }
			]
		});
	await touch.send('Input.dispatchTouchEvent', {
		type: 'touchStart',
		touchPoints: [{ x: x - from / 2, y, id: 0 }]
	});
	await send('touchStart', from);
	for (let i = 1; i <= 8; i++) await send('touchMove', from + ((to - from) * i) / 8);
	const during = (await square(page, 7, 5).boundingBox())!;
	await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
	return during;
}

test('two fingers change the size of the board on a phone @chromium', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await dealUntil(page, (rack) => !rack.includes('*'));
	const small = (await square(page, 7, 5).boundingBox())!;
	const [x, y] = [small.x + small.width / 2, small.y + small.height / 2];
	const during = await pinch(page, x, y, 60, 108);
	const after = (await square(page, 7, 5).boundingBox())!;
	expect(after.width / small.width).toBeCloseTo(1.8, 1);
	// it stays between the fingers and nothing jumps when they are lifted
	expect(Math.abs(after.x + after.width / 2 - x)).toBeLessThan(2);
	expect(Math.abs(after.y + after.height / 2 - y)).toBeLessThan(2);
	expect(Math.abs(after.x - during.x)).toBeLessThan(1.5);
	expect(Math.abs(after.y - during.y)).toBeLessThan(1.5);
	await expect(page.locator('.cursor')).toHaveCount(0); // it wasn't a tap
	expect(await page.evaluate(() => visualViewport!.scale)).toBe(1);

	// from there further, but not without end
	await pinch(page, x, y, 40, 300);
	const biggest = (await square(page, 7, 5).boundingBox())!.width;
	expect(biggest).toBeGreaterThan(60);
	expect(biggest).toBeLessThan(80);

	// a finger on a laid letter doesn't take it back nor move it
	await square(page, 7, 5).tap();
	await rackTiles(page).first().tap();
	await expect(square(page, 7, 5).locator('.letter')).toBeVisible();
	await page.waitForTimeout(600);
	const laid = (await square(page, 7, 5).boundingBox())!;
	await pinch(page, laid.x + laid.width / 2 + 30, laid.y + laid.height / 2, 60, 40);
	await expect(square(page, 7, 5).locator('.letter')).toBeVisible();
	await expect(rackTiles(page)).toHaveCount(6);

	await pinch(page, x, y, 250, 40);
	await expect(wholeBoard(page)).toHaveCount(0);
	await page.waitForTimeout(500);
	expect((await square(page, 7, 5).boundingBox())!).toEqual(small);
	await expect(page.locator('.cursor')).toHaveCount(0);
});

test('hiding the bars of a phone browser changes nothing', async ({ browser }) => {
	const { page } = await signUp(browser, { ...PHONE, viewport: { width: 390, height: 600 } });
	await startComputerGame(page, 'Střední');
	const width = async () => (await page.locator('.board .board').boundingBox())!.width;
	const small = await width();
	for (const height of [660, 760, 600]) {
		await page.setViewportSize({ width: 390, height });
		await page.waitForTimeout(100);
		expect(await width()).toBe(small);
	}
	// neither does it end the zoom
	await square(page, 7, 7).tap();
	await page.setViewportSize({ width: 390, height: 760 });
	await page.waitForTimeout(400);
	await expect(wholeBoard(page)).toBeVisible();
	await wholeBoard(page).tap();
	// a turned phone gets a new layout
	await page.setViewportSize({ width: 760, height: 390 });
	await expect(rackTiles(page).last()).toBeInViewport({ ratio: 1 });
	await expect(square(page, 14, 14)).toBeInViewport({ ratio: 1 });
});

for (const width of [360, 390]) {
	test(`letters don't jump on a phone ${width} wide`, async ({ browser }) => {
		const { page } = await signUp(browser, { ...PHONE, viewport: { width, height: 640 } });
		await dealUntil(page, (rack) => !rack.includes('*'));
		const top = async () => (await page.locator('.rack:not(.letter)').boundingBox())!.y;
		const start = await top();
		await square(page, 7, 3).tap();
		await expect(page.getByText('Teď ťukej na písmena.')).toBeVisible();
		expect(await top()).toBeCloseTo(start, 1);
		for (let left = 6; left >= 0; left--) {
			await rackTiles(page).first().tap();
			await expect(rackTiles(page)).toHaveCount(left);
			await page.waitForTimeout(350); // the dictionary answers
			expect(await top()).toBeCloseTo(start, 1);
		}
		// a text longer than any other
		await page
			.locator('.status')
			.evaluate((text) => (text.textContent = 'dlouhé slovo '.repeat(20)));
		expect(await top()).toBeCloseTo(start, 1);
		await wholeBoard(page).tap();
		await page.waitForTimeout(600);
		expect(await top()).toBeCloseTo(start, 1);
	});
}

test('the board stays big when the connection comes back', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	const sockets: WebSocketRoute[] = [];
	await page.routeWebSocket(/\/live/, (socket) => {
		socket.connectToServer();
		sockets.push(socket);
	});
	await startComputerGame(page, 'Střední');
	await square(page, 7, 7).tap();
	await expect(wholeBoard(page)).toBeVisible();
	await sockets[0]!.close();
	await expect.poll(() => sockets.length).toBe(2);
	await page.waitForTimeout(500);
	await expect(wholeBoard(page)).toBeVisible();
});

test('squares get big enough for a finger on a phone', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await dealUntil(page, hasWord);
	expect(await squareWidth(page)).toBeLessThan(25);

	// a tap enlarges the board around the finger in one movement
	await page.evaluate(() => {
		const all: number[][] = ((window as unknown as { seen: number[][] }).seen = []);
		(function watch() {
			const box = document.querySelector('[data-square="110"]')!.getBoundingClientRect();
			all.push([box.x + box.width / 2, box.y + box.height / 2]);
			requestAnimationFrame(watch);
		})();
	});
	const before = (await square(page, 7, 5).boundingBox())!;
	await square(page, 7, 5).tap();
	await page.waitForTimeout(600);
	expect(await squareWidth(page)).toBeGreaterThan(44);
	const after = (await square(page, 7, 5).boundingBox())!;
	const middle = (box: typeof before) => [box.x + box.width / 2, box.y + box.height / 2];
	for (const i of [0, 1]) expect(Math.abs(middle(after)[i]! - middle(before)[i]!)).toBeLessThan(3);
	const seen = await page.evaluate(() => (window as unknown as { seen: number[][] }).seen);
	for (const i of [0, 1]) {
		const places = seen.map((place) => place[i]!);
		expect(Math.max(...places) - Math.min(...places)).toBeLessThan(3);
	}
	// letters then follow one after another
	await expect(rackTiles(page).last()).toBeInViewport({ ratio: 1 });
	for (let i = 0; i < 5; i++) {
		const next = rackTiles(page).filter({ hasNotText: '*' }).first();
		if (!(await next.count())) break;
		await next.tap();
		await expect(square(page, 7, 5 + i).locator('.letter')).toBeVisible();
	}
	await page.waitForTimeout(600);
	await expect(square(page, 7, 9)).toBeInViewport({ ratio: 1 }); // the board follows the word

	// the shrinking board never covers what is around it
	const spilled = await page.evaluate(async () => {
		const board = document.querySelector<HTMLElement>('.board .board')!;
		const frame = board.closest<HTMLElement>('.window')!;
		document.querySelector<HTMLElement>('[aria-label="Ukázat celou desku"]')!.click();
		const start = performance.now();
		let most = 0;
		while (performance.now() - start < 500) {
			await new Promise(requestAnimationFrame);
			const over = board.getBoundingClientRect().right - frame.getBoundingClientRect().right;
			if (getComputedStyle(frame).overflowX === 'visible') most = Math.max(most, over);
		}
		return most;
	});
	expect(spilled).toBeLessThan(1);
	expect(await squareWidth(page)).toBeLessThan(25);

	// with a chosen letter the first tap only enlarges the board
	await page.getByRole('button', { name: 'Vrátit písmena' }).click();
	await page.keyboard.press('Escape');
	await rackTiles(page).filter({ hasNotText: '*' }).first().tap();
	await square(page, 3, 3).tap();
	await expect(laid(page)).toHaveCount(0);
	await page.waitForTimeout(600);
	await square(page, 3, 4).tap();
	await expect(square(page, 3, 4).locator('.letter')).toBeVisible();
	await page.getByRole('button', { name: 'Vrátit písmena' }).click();

	// after a move the whole board is seen again
	await expect(wholeBoard(page)).toBeVisible();
	await pass(page);
	await expect(history(page)).toHaveCount(2);
	await expect(wholeBoard(page)).toHaveCount(0);
});

for (const width of [320, 375]) {
	test(`no page scrolls sideways on a phone ${width} wide`, async ({ browser }) => {
		const context = await browser.newContext({ ...PHONE, viewport: { width, height: 616 } });
		const page = await context.newPage();
		const check = async () => {
			await expect(page.locator('main')).toBeVisible();
			const real = await page.evaluate(() => document.documentElement.scrollWidth);
			expect(real, page.url()).toBeLessThanOrEqual(width);
		};
		for (const path of ['/', '/registrace', '/prihlaseni']) {
			await page.goto(path);
			await check();
		}
		await page.goto('/registrace');
		await register(page, `siroky${process.pid}x${width}`);
		await page.goto('/');
		await page.getByRole('button', { name: 'Pozvat kamaráda' }).tap();
		await page.waitForURL('/pozvanka/*');
		await check();
		const link = page.url();
		for (const path of ['/', '/nastaveni', '/seznam-her', '/slovnik']) {
			await page.goto(path);
			await check();
		}
		const friend = await (await browser.newContext({ ...PHONE })).newPage();
		await friend.setViewportSize({ width, height: 616 });
		await friend.goto(link);
		await expect(friend.getByRole('heading')).toContainText('tě zve ke hře');
		expect(await friend.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
			width
		);
	});
}

test('the app can be installed @chromium', async ({ page, request }) => {
	await page.goto('/');
	const link = await page.locator('link[rel=manifest]').getAttribute('href');
	const manifest = await (await request.get(new URL(link!, page.url()).href)).json();
	expect(manifest).toMatchObject({ display: 'standalone', start_url: '/' });
	const icons = [
		...manifest.icons.map((icon: { src: string }) => icon.src),
		'/apple-touch-icon.png'
	];
	for (const icon of icons) {
		expect((await request.get(icon)).headers()['content-type']).toBe('image/png');
	}
	// the browser finds nothing that would stop it
	const session = await page.context().newCDPSession(page);
	const { installabilityErrors } = await session.send('Page.getInstallabilityErrors');
	const real = installabilityErrors.filter(({ errorId }) => errorId !== 'in-incognito');
	expect(real).toEqual([]);
});

for (const [name, viewport] of Object.entries({
	small: { width: 360, height: 640 },
	common: { width: 390, height: 664 },
	'375 wide': { width: 375, height: 616 },
	turned: { width: 740, height: 360 }
})) {
	test(`the whole game fits a ${name} phone`, async ({ browser }) => {
		const { page } = await signUp(browser, { viewport, hasTouch: true, isMobile: true });
		await startComputerGame(page, 'Střední');
		for (const part of [square(page, 0, 0), square(page, 14, 14), rackTiles(page).last()]) {
			await expect(part).toBeInViewport({ ratio: 1 });
		}
		await expect(page.getByRole('button', { name: 'Zahrát' })).toBeInViewport({ ratio: 1 });
		// upright the board goes from edge to edge
		const board = (await page.locator('.board .board').boundingBox())!;
		if (viewport.width < viewport.height) expect(board.width).toBe(viewport.width - 12);
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
			viewport.width
		);
	});
}

test('laid letters survive a reload', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, hasWord);
	await square(page, 7, 6).click();
	await page.keyboard.type('ano');
	await expect(laid(page)).toHaveCount(3);
	await page.reload();
	await expect(rackTiles(page)).toHaveCount(4);
	await playAno(page);
	// the played ones are gone
	await page.reload();
	await expect(rackTiles(page)).toHaveCount(7);
	await expect(laid(page)).toHaveCount(0);
});

test('a hint lays a word that can be played', async ({ browser }) => {
	const { page } = await signUp(browser);
	// with some letters the best advice is to exchange them
	let advice;
	do {
		await dealUntil(page, hasWord);
		advice = await (await page.request.get(`/api/games/${gameId(page)}/hint`)).json();
	} while (advice.type !== 'play');
	await more(page, 'Poradit slovo');
	await expect(page.locator('.badge.right')).toBeVisible();
	await page.getByRole('button', { name: /Zahrát za/ }).click();
	await expect(history(page)).toHaveCount(2);
});

// anybody can be matched with anybody, so these can't run at the same time
test.describe('random opponents', () => {
	test.describe.configure({ mode: 'default' });

	test('two people play each other', async ({ browser }) => {
		let [first, second] = [await signUp(browser), await signUp(browser)];
		for (const { page } of [first, second]) {
			await page.getByRole('button', { name: 'Najít soupeře' }).click();
		}
		await Promise.all([first, second].map(({ page }) => page.waitForURL('/hra/*')));
		expect(gameId(first.page)).toBe(gameId(second.page));
		// whoever got to the server first starts
		if ((await state(second.page)).yourTurn) [first, second] = [second, first];
		await expect(second.page.locator('.player').nth(1)).toContainText(first.nickname);

		// the letters of the opponent stay secret
		const view = await state(second.page);
		expect(view).toMatchObject({ yourTurn: false, opponentRack: null });
		const analysis = await second.page.request.post(`/api/games/${gameId(second.page)}/analysis`, {
			data: { moves: 0, deep: false }
		});
		expect(analysis.status()).toBe(409);
		const early = await second.page.request.post(`/api/games/${gameId(second.page)}/moves`, {
			data: { type: 'pass' }
		});
		expect(await early.json()).toEqual({ error: 'not_your_turn' });

		// a hint would be cheating
		const hint = await first.page.request.get(`/api/games/${gameId(first.page)}/hint`);
		expect(await hint.json()).toEqual({ error: 'no_hints' });
		await first.page.getByRole('button', { name: 'Další' }).click();
		await expect(first.page.getByRole('button', { name: 'Vzdát hru' })).toBeVisible();
		await expect(first.page.getByRole('button', { name: 'Poradit slovo' })).toHaveCount(0);
		await first.page.keyboard.press('Escape');

		// a word can be prepared before the turn, but not played
		await square(second.page, 7, 7).click();
		await rackTiles(second.page).filter({ hasNotText: '*' }).first().click();
		await expect(laid(second.page)).toHaveCount(1);
		await expect(second.page.getByRole('button', { name: 'Zahrát' })).toBeDisabled();
		await second.page.keyboard.press('Escape');

		// a stranger can't see the game at all
		const stranger = await signUp(browser);
		const url = `/api/games/${gameId(first.page)}`;
		expect((await stranger.page.request.get(url)).status()).toBe(404);

		// turns alternate live, four passes end the game
		for (const { page } of [first, second, first, second]) {
			await expect(page.getByRole('button', { name: 'Vyměnit' })).toBeEnabled();
			await pass(page);
		}
		for (const { page } of [first, second]) {
			await expect(page.getByText('Čtyři tahy po sobě')).toBeVisible();
		}
		const [a, b] = [await state(first.page), await state(second.page)];
		expect(a.me.score).toBe(b.opponent.score);
		expect(a.opponentRack).toBe(b.rack);
	});

	test('a game left by the opponent can be won', async ({ browser }) => {
		let [first, second] = [await signUp(browser), await signUp(browser)];
		for (const { page } of [first, second]) await page.goto('/hledani-hry');
		await Promise.all([first, second].map(({ page }) => page.waitForURL('/hra/*')));
		if ((await state(second.page)).yourTurn) [first, second] = [second, first];
		const claim = (page: Page) => page.getByRole('button', { name: 'Ukončit výhrou' });
		const early = await second.page.request.post(`/api/games/${gameId(second.page)}/claim`);
		expect(await early.json()).toEqual({ error: 'too_early' });

		await claim(second.page).click();
		await expect(second.page.getByText('Soupeř přestal hrát.')).toBeVisible();
		await expect(first.page.getByText('Prohra', { exact: true })).toBeVisible();
		await expect(claim(first.page)).toHaveCount(0);
	});
});

test('friends play without a time limit', async ({ browser }) => {
	const { page, nickname } = await signUp(browser);
	await page.goto('/');
	await page.getByRole('button', { name: 'Pozvat kamaráda' }).click();
	const link = await page.getByLabel('Odkaz na hru').inputValue();
	await page.goto('/'); // the invitation doesn't need its page
	await page.getByRole('button', { name: 'Pozvat kamaráda' }).click();
	await expect(page.getByLabel('Odkaz na hru')).toHaveValue(link);
	await page.goto('/');

	// whoever gets the link makes an account first and returns to the invitation
	const friend = await (await browser.newContext()).newPage();
	await friend.goto(link);
	await expect(friend.getByRole('heading')).toHaveText(`${nickname} tě zve ke hře`);
	await friend.getByRole('link', { name: 'Založit účet' }).last().click();
	await register(friend, `${nickname}pritel`);
	await friend.waitForURL(link);
	await friend.getByRole('button', { name: /Začít hru|Hrát bez/ }).click();
	await friend.waitForURL('/hra/*');

	// both get back to the game by the link, nobody else does
	const game = gameId(friend);
	for (const player of [page, friend]) {
		await player.goto(link);
		await player.waitForURL(`/hra/${game}`);
	}
	const stranger = await (await browser.newContext()).newPage();
	await stranger.goto(link);
	await expect(stranger.getByRole('heading')).toHaveText('Tuhle pozvánku už někdo přijal');
	// the friend in another browser signs in and is back in the game
	await stranger.getByRole('main').getByRole('link', { name: 'Přihlásit se' }).click();
	await stranger.getByLabel('E-mail').fill(`${nickname}pritel@example.com`);
	await stranger.getByLabel('Heslo').fill('test-heslo');
	await stranger.getByRole('button', { name: 'Přihlásit se' }).click();
	await stranger.waitForURL(`/hra/${game}`);
	await stranger.close();

	// waiting doesn't win
	expect((await state(friend)).claimIn).toBeNull();
	await friend.waitForTimeout(4500);
	await expect(friend.getByRole('button', { name: 'Ukončit výhrou' })).toHaveCount(0);
	const claim = await friend.request.post(`/api/games/${game}/claim`);
	expect(await claim.json()).toEqual({ error: 'too_early' });

	// a move made while the other one is away waits for them
	await friend.goto('about:blank');
	await pass(page);
	await friend.goto('/');
	await expect(friend.locator('.running .turn')).toHaveText('Jsi na tahu');
	await friend.locator('.running a').click();
	await pass(friend);

	// both start the same next game
	await more(page, 'Vzdát hru');
	await page.getByRole('dialog').getByRole('button', { name: 'Vzdát hru' }).click();
	for (const player of [page, friend]) {
		await player.getByRole('dialog').getByRole('button', { name: 'Hrát znovu' }).click();
		await player.waitForURL((url) => !url.pathname.endsWith(game));
		await expect(rackTiles(player)).toHaveCount(7);
	}
	expect(gameId(page)).toBe(gameId(friend));
});

/** Two friends in a game without a time limit. */
async function friends(browser: Browser): Promise<[Page, Page]> {
	const [{ page: first }, { page: second }] = [await signUp(browser), await signUp(browser)];
	const { code } = await (await first.request.post('/api/invitations', { data: {} })).json();
	const accepted = await second.request.post(`/api/invitations/${code}`, { data: {} });
	const { gameId: id } = await accepted.json();
	for (const player of [first, second]) {
		await player.goto(`/hra/${id}`);
		await expect(rackTiles(player)).toHaveCount(7);
	}
	return [first, second];
}

test('a game that ended without the player waits on the main page', async ({ browser }) => {
	const [first, second] = await friends(browser);
	const path = new URL(first.url()).pathname;
	await second.goto('/');
	await expect(second.locator('.running .turn')).toHaveText('Hraje soupeř');
	await more(first, 'Vzdát hru');
	await first.getByRole('dialog').getByRole('button', { name: 'Vzdát hru' }).click();
	await expect(first.getByRole('dialog')).toContainText('Prohra');
	await second.reload();
	await second.locator('.running a', { hasText: 'Výhra' }).click();
	await second.waitForURL(path);
	const dialog = second.getByRole('dialog');
	await expect(dialog).toContainText('Výhra!');

	// a rematch that can't start says so where it can be seen, and can be tried again
	await second.route('**/rematch', (route) => route.abort());
	await dialog.getByRole('button', { name: 'Hrát znovu' }).click();
	await expect(dialog.getByRole('alert')).toContainText('Nelze se připojit');
	await second.unroute('**/rematch');
	await expect(dialog.getByRole('button', { name: 'Hrát znovu' })).toBeEnabled();
	await second.goto('/');
	await expect(second.locator('.levels')).toBeVisible();
	await expect(second.locator('.running')).toHaveCount(0);
});

test('a prepared word does not hide the move of the opponent', async ({ browser }) => {
	const [first, second] = await friends(browser);
	await expect(first.locator('.opponent .note')).toHaveText('');
	await expect(second.locator('.opponent .note')).toHaveText('na tahu'); // no dots for people
	await square(second, 0, 0).click();
	// a joker would ask for its letter
	await drag(second, rackTiles(second).filter({ hasNotText: '*' }).first(), square(second, 0, 0));
	await expect(rackTiles(second)).toHaveCount(6);
	await pass(first);
	const status = second.locator('.status');
	await expect(status).toContainText('Jsi na tahu.');
	await second.reload();
	await expect(rackTiles(second)).toHaveCount(6);
	await expect(status).toContainText('Jsi na tahu.');
	await second.keyboard.press('Escape');
	await drag(second, rackTiles(second).nth(1), square(second, 0, 0));
	await expect(status).not.toContainText('Jsi na tahu.');
});

test('without the server the app remembers who is playing', async ({ browser }) => {
	const [first] = await friends(browser);
	await first.goto('/');
	await expect(first.locator('.running a')).toHaveCount(1);
	await first.route('**/api/**', (route) => route.abort());
	await first.reload();
	await expect(first.getByText('Server teď není dostupný')).toBeVisible();
	await expect(first.locator('.running a')).toHaveCount(1);
	await expect(first.getByRole('link', { name: 'Založit účet' })).toHaveCount(0);
	await first.getByRole('link', { name: 'Moje hry' }).click();
	await expect(first.getByRole('button', { name: 'Zkusit znovu' })).toBeVisible();
	await first.unroute('**/api/**');
	await expect(first.getByRole('heading', { name: 'Moje hry' })).toBeVisible({ timeout: 15_000 });
});

test('the message about a lost server fits on a small phone', async ({ browser }) => {
	const { page } = await signUp(browser, { ...PHONE, viewport: { width: 320, height: 616 } });
	await page.goto('/', { waitUntil: 'networkidle' });
	await page.route('**/api/**', (route) => route.abort());
	await page.reload();
	await expect(page.getByText('Nepřipojeno k serveru')).toBeInViewport({ ratio: 1 });
	await expect(page.getByTitle('Nastavení')).toBeInViewport({ ratio: 1 });
	expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
	await page.screenshot({ path: '../target/offline.png' });
});

test('a game of somebody who got signed out leads to signing in', async ({ browser }) => {
	const [first] = await friends(browser);
	const path = new URL(first.url()).pathname;
	await first.context().clearCookies();
	await first.evaluate(() => window.dispatchEvent(new Event('online')));
	await first.waitForURL(`/prihlaseni?zpet=${encodeURIComponent(path)}`);
});

test('a finished analysis is ready at the next visit', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Nejlehčí');
	await pass(page);
	await expect(history(page)).toHaveCount(2);
	const id = gameId(page);
	await page.request.post(`/api/games/${id}/moves`, { data: { type: 'resign' } });
	const analyse = async () => {
		const start = Date.now();
		const data = { moves: 0, deep: true };
		const answer = await page.request.post(`/api/games/${id}/analysis`, { data });
		return { text: await answer.text(), time: Date.now() - start };
	};
	const first = await analyse();
	const second = await analyse();
	expect(JSON.parse(first.text).length).toBeGreaterThan(0);
	expect(second.text).toBe(first.text);
	expect(second.time).toBeLessThan(300);
	// a lost connection doesn't stop it
	let lost = 0;
	await page.route('**/analysis', (route) => (lost++ < 2 ? route.abort() : route.continue()));
	await page.goto(`/analyza-hry/${id}`);
	await expect(page.locator('.statistics')).not.toContainText('…', { timeout: 40_000 });
	expect(lost).toBeGreaterThan(2);

	// the next visit computes and asks for nothing
	await expect(page.locator('.loading')).toHaveCount(0, { timeout: 40_000 });
	let asked = 0;
	page.on('request', (request) => {
		if (request.method() === 'POST' && request.url().endsWith('/analysis')) asked++;
	});
	await page.reload();
	await expect(page.locator('.statistics')).not.toContainText('…');
	await expect(page.locator('.loading')).toHaveCount(0);
	await page.waitForTimeout(500);
	expect(asked).toBe(0);
});

for (const [device, options] of [
	['a computer', undefined],
	['a phone', PHONE]
] as const) {
	test(`the analysis on ${device} shows the missed bingo`, async ({ browser }) => {
		const { page } = await signUp(browser, options);
		await dealUntil(page, hasWord);
		await pass(page);
		await expect(history(page)).toHaveCount(2);
		const id = gameId(page);
		await page.request.post(`/api/games/${id}/moves`, { data: { type: 'resign' } });
		// such letters are rare, so one of the found words pretends to be long
		const word = 'NEJLEPŠ';
		await page.route('**/analysis', async (route) => {
			const response = await route.fetch();
			const body = await response.json();
			const isFirst =
				route.request().method() === 'POST' && route.request().postDataJSON().moves === 0;
			if (isFirst) {
				const play = body.find((move: { type: string }) => move.type === 'play');
				const tiles = [...word].map((letter, i) => ({ row: 7, col: 4 + i, letter, joker: false }));
				Object.assign(play, { word, row: 7, col: 4, direction: 'horizontal', tiles, leave: '' });
			}
			await route.fulfill({ response, json: body });
		});
		await page.goto(`/analyza-hry/${id}`);
		await expect(page.locator('.statistics')).toContainText('0 z 1', { timeout: 40_000 });
		await expect(page.locator('.loading')).toHaveCount(0, { timeout: 40_000 });
		await page.locator('summary').click();
		await expect(page.locator('.move').first().locator('.bingo')).toHaveText('šlo bingo');
		await page.screenshot({ path: `../target/bingo-list-${device}.png`, fullPage: true });
		await expect(page.locator('.missed .heading')).toHaveText(/Přehlédnutá binga\s*1/);
		await expect(page.locator('.missed .moment')).toContainText(`${word} 8E`);
		await page.locator('.missed .moment').click();
		// it is on the board right away
		await expect(square(page, 7, 4)).toContainText('N');
		await expect(square(page, 7, 10)).toContainText('Š');
		await expect(page.locator('.table .bingo').first()).toHaveText('bingo');
		await page.waitForTimeout(700);
		await page.screenshot({ path: `../target/bingo-${device}.png`, fullPage: true });
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
			page.viewportSize()!.width
		);
	});
}

for (const [device, options] of [
	['a computer', {}],
	['a phone', PHONE]
] as const) {
	test(`the dictionary is explained on ${device}`, async ({ browser }) => {
		// also without an account
		const page = await (await browser.newContext(options)).newPage();
		await page.goto('/');
		await page.getByRole('link', { name: 'Slovník' }).click();
		const word = page.getByLabel('Platí tohle slovo?');
		const answer = page.locator('.answer');
		await word.fill('psem');
		await expect(answer).toHaveText(/PSEM\s+platí/);
		await word.fill('Praha');
		await expect(answer).toHaveText(/PRAHA\s+ve slovníku není/);
		await word.fill('');
		await expect(answer).toHaveText('');

		const unknown = async (words: string[]) => {
			const response = await page.request.post('/api/words', { data: { words } });
			return (await response.json()) as string[];
		};
		const kinds = page.locator('.kinds details');
		await expect(kinds).toHaveCount(10);
		for (const kind of await kinds.all()) {
			await kind.locator('summary').click();
			const examples = (await kind.locator('i').innerText()).split(', ');
			expect(await unknown(examples)).toEqual([]);
			const no = kind.locator('.no p');
			if (!(await no.count())) continue;
			// "Obecná čeština: kterej, mýho."
			const wrong = (await no.innerText()).split(': ').at(-1)!.split('.')[0]!.split(', ');
			expect(await unknown(wrong)).toEqual(wrong);
		}
		await kinds.first().locator('summary').click();
		await word.fill('nejhezčí');
		await expect(answer).toContainText('platí');
		await page.screenshot({ path: `../target/slovnik-${device}.png`, fullPage: true });
		const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
		expect(wide).toBeLessThanOrEqual(0);
	});
}

test('a game under the mouse does not melt into the page @chromium', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Nejlehčí');
	const color = (locator: Locator) =>
		locator.evaluate((element) => getComputedStyle(element).backgroundColor);
	for (const colorScheme of ['light', 'dark'] as const) {
		await page.emulateMedia({ colorScheme });
		await page.goto('/');
		const game = page.locator('.running a').first();
		const still = await color(game);
		await game.hover();
		expect(await color(game)).not.toBe(still);
		expect(await color(game)).not.toBe(await color(page.locator('body')));
		await page.screenshot({ path: `../target/hover-${colorScheme}.png` });
	}
});

test('everybody plays everybody in a league', async ({ browser }) => {
	const { page, nickname } = await signUp(browser);
	await page.goto('/');
	await page.getByRole('button', { name: 'Založit ligu' }).click();
	await page.getByLabel('Název').fill('Rodina');
	await page.getByRole('dialog').getByRole('button', { name: 'Založit' }).click();
	await page.waitForURL('/liga/*');
	const link = await page.getByLabel('Odkaz do ligy').inputValue();
	expect(link).toBe(page.url());

	// one comes without an account, the other one has it
	const first = await (await browser.newContext()).newPage();
	await first.goto(link);
	await expect(first.getByRole('heading')).toHaveText('Rodina');
	await expect(first.getByText(`Liga, kterou hrají: ${nickname}`)).toBeVisible();
	await first.getByRole('main').getByRole('link', { name: 'Založit účet' }).click();
	await register(first, `${nickname}str`);
	await first.waitForURL(link);
	const { page: second } = await signUp(browser);
	await second.goto(link);
	for (const player of [first, second]) {
		await player.getByRole('button', { name: /^Přidat se/ }).click();
		await expect(player.getByRole('heading', { name: 'Tabulka' })).toBeVisible();
	}

	// all see all games, but open only their own
	await page.reload();
	await expect(page.locator('tbody tr')).toHaveCount(3);
	await expect(page.locator('.running li')).toHaveCount(3);
	await expect(page.locator('.running a')).toHaveCount(2);

	// the games and the table are on the main page
	await page.goto('/');
	await expect(page.locator('.running li')).toHaveCount(2);
	await expect(page.locator('.running').getByText('Rodina')).toHaveCount(2);
	await expect(page).toHaveTitle('Slovosled – slovní hra v češtině');
	await expect(page.getByRole('heading', { name: 'Liga Rodina' })).toBeVisible();
	await expect(page.locator('tbody tr')).toHaveCount(3);

	// after a game the next one is there at once
	await page
		.locator('.running a')
		.filter({ hasText: `${nickname}str` })
		.click();
	await page.waitForURL('/hra/*');
	const game = gameId(page);
	await expect(page).toHaveTitle(/^\S+str(: jsi na tahu)? \(Rodina\) – Slovosled$/);
	await more(page, 'Vzdát hru');
	await page.getByRole('dialog').getByRole('button', { name: 'Vzdát hru' }).click();
	await expect(page).toHaveTitle(/^\S+str: prohra/);
	await page.getByRole('dialog').getByRole('button', { name: 'Další hra v lize' }).click();
	await page.waitForURL((url) => !url.pathname.endsWith(game));
	await expect(rackTiles(page)).toHaveCount(7);
	await second.reload();
	await expect(second.locator('.finished')).toContainText(`Výhra: ${nickname}str`);
	await expect(second.locator('tbody tr').first()).toContainText(`${nickname}str`);
	await expect(second.locator('.running li')).toHaveCount(3);

	await second.getByRole('button', { name: 'Opustit ligu' }).click();
	await second.getByRole('dialog').getByRole('button', { name: 'Opustit ligu' }).click();
	await second.waitForURL('/');
	await expect(second.getByRole('heading', { name: 'Liga Rodina' })).toHaveCount(0);
	await expect(second.locator('.running li')).toHaveCount(2);
});

test('tiles on the rack are pushed only to the nearest gap', async ({ browser }) => {
	const { page } = await signUp(browser);
	// a joker would ask for its letter
	await dealUntil(page, (rack) => !rack.includes('*'));
	const slot = (index: number) => page.locator('[data-slot]').nth(index);
	const ids = async () => {
		const slots = await page.locator('[data-slot]').all();
		return Promise.all(
			slots.map(async (slot) => {
				const tile = slot.locator('[data-rack-tile]');
				return (await tile.count()) ? tile.getAttribute('data-rack-tile') : null;
			})
		);
	};
	const before = await ids();
	await drag(page, slot(3), square(page, 7, 7));
	await expect(rackTiles(page)).toHaveCount(6);
	await drag(page, slot(6), slot(2));
	await expect(slot(6).locator('[data-rack-tile]')).toHaveCount(0);
	const [a, b, c, , e, f, g] = before;
	expect(await ids()).toEqual([a, b, g, c, e, f, null]);
});

test('a dragged tile shows where it lands and swaps with a laid one', async ({ browser }) => {
	const { page } = await signUp(browser);
	await dealUntil(page, (rack) => !rack.includes('*'));
	const id = async (at: Locator) => at.locator('[data-tile]').getAttribute('data-tile');
	const slot = (index: number) => page.locator('[data-slot]').nth(index);
	const [a, b, c] = [await id(slot(0)), await id(slot(1)), await id(slot(2))];
	const [left, right] = [square(page, 7, 7), square(page, 7, 8)];
	const seenAt = async (tile: string | null, place: Locator) => {
		const [seen, box] = [
			(await page.locator(`[data-ghost="${tile}"]`).boundingBox())!,
			(await place.boundingBox())!
		];
		expect(Math.abs(seen.x - box.x) + Math.abs(seen.y - box.y)).toBeLessThan(2);
	};
	const hold = async (from: Locator, to: Locator) => {
		const [start, end] = [(await from.boundingBox())!, (await to.boundingBox())!];
		await page.mouse.move(start.x + 8, start.y + 8);
		await page.mouse.down();
		// not in the middle, the tile is still seen exactly on the square
		await page.mouse.move(end.x + end.width - 5, end.y + 5, { steps: 5 });
	};
	await hold(slot(0), left);
	await seenAt(a, left);
	await page.mouse.up();
	await drag(page, slot(1), right);

	// on the board
	await hold(left, right);
	await seenAt(a, right);
	await seenAt(b, left);
	await page.mouse.up();
	await expect(page.locator('[data-ghost]')).toHaveCount(0);
	expect([await id(left), await id(right)]).toEqual([b, a]);

	// from the rack
	await hold(slot(2), left);
	await seenAt(b, slot(2));
	await page.mouse.up();
	await expect(page.locator('[data-ghost]')).toHaveCount(0);
	expect([await id(left), await id(slot(2))]).toEqual([c, b]);
	await expect(rackTiles(page)).toHaveCount(5);
});

test('tiles are swapped by a finger @chromium', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await dealUntil(page, (rack) => !rack.includes('*'));
	const letter = (row: number, col: number) => square(page, row, col).locator('.letter');
	await touchDrag(page, rackTiles(page).first(), square(page, 7, 7));
	await expect(wholeBoard(page)).toBeVisible();
	await page.waitForTimeout(600);
	await touchDrag(page, rackTiles(page).first(), square(page, 7, 8));
	await expect(rackTiles(page)).toHaveCount(5);
	await page.waitForTimeout(600);
	const tile = (col: number) => square(page, 7, col).locator('[data-tile]');
	const ids = [await tile(7).getAttribute('data-tile'), await tile(8).getAttribute('data-tile')];
	await touchDrag(page, square(page, 7, 7).locator('.draggable'), square(page, 7, 8));
	await expect(tile(7)).toHaveAttribute('data-tile', ids[1]!);
	await expect(tile(8)).toHaveAttribute('data-tile', ids[0]!);
	await expect(letter(7, 7)).toBeVisible();
	await expect(rackTiles(page)).toHaveCount(5);
});

test('a chosen letter is shown where the mouse is @chromium', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Střední');
	await rackTiles(page).first().click();
	await square(page, 5, 5).hover();
	await expect(square(page, 5, 5).locator('.held')).toBeVisible();
	await square(page, 7, 7).hover();
	await expect(page.locator('.held')).toHaveCount(1);
	await square(page, 7, 7).click();
	await expect(square(page, 7, 7).locator('[data-tile]')).toBeVisible();
	await expect(page.locator('.held')).toHaveCount(0);
});

test('an invitation opens the game for those who wait', async ({ browser }) => {
	const { page } = await signUp(browser);
	await page.goto('/');
	await page.getByRole('button', { name: 'Pozvat kamaráda' }).click();
	const link = await page.getByLabel('Odkaz na hru').inputValue();
	const { page: friend } = await signUp(browser);
	await friend.goto(link);
	await friend.getByRole('button', { name: /Začít hru|Hrát bez/ }).click();
	await Promise.all([page.waitForURL('/hra/*'), friend.waitForURL('/hra/*')]);
	expect(gameId(friend)).toBe(gameId(page));
});

test('the app starts at once with a slow server', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Střední');
	await page.goto('/');
	await expect(page.locator('.running a')).toHaveCount(1);
	// another game was started elsewhere in the meantime
	await page.request.post('/api/games', { data: { difficulty: 1 } });
	let slow = true;
	await page.route('**/api/me', async (route) => {
		if (slow) await new Promise((resolve) => setTimeout(resolve, 3000));
		await route.continue();
	});
	const start = Date.now();
	await page.goto('/');
	await expect(page.locator('.running a')).toHaveCount(1);
	expect(Date.now() - start).toBeLessThan(2500);
	await expect(page.locator('#start')).toHaveCount(0);
	slow = false;
	await expect(page.locator('.running a')).toHaveCount(2);
	// signed out elsewhere
	slow = true;
	await page.context().clearCookies();
	await page.goto('/');
	await expect(page.locator('.running a')).toHaveCount(2);
	await expect(page.getByRole('link', { name: 'Založit účet' })).toBeVisible();
});

test('the app opens without a connection @chromium', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	await startComputerGame(page, 'Střední');
	await page.goto('/');
	await page.evaluate(async () => {
		await navigator.serviceWorker.ready;
		while (!navigator.serviceWorker.controller) await new Promise((r) => setTimeout(r, 50));
	});
	await page.reload();
	await expect(page.locator('.running a')).toHaveCount(1);
	await page.context().setOffline(true);
	await page.reload();
	await expect(page.getByText('Chybí připojení k internetu.')).toBeVisible();
	await expect(page.locator('.running a')).toHaveCount(1);
	await page.locator('.running a').tap();
	await expect(page.getByRole('button', { name: 'Zkusit znovu' })).toBeVisible();
	await page.context().setOffline(false);
	await expect(rackTiles(page)).toHaveCount(7);
});

test('points at the edge of the board do not widen the page', async ({ browser }) => {
	const { page } = await signUp(browser, PHONE);
	// plays by the hints until one of them leads to the last column
	const game = page.request;
	const start = async () =>
		(await (await game.post('/api/games', { data: { difficulty: 1 } })).json()).id;
	let id = await start();
	for (;;) {
		let now: Game;
		await expect(async () => {
			now = await (await game.get(`/api/games/${id}`)).json();
			expect(now.yourTurn || now.result).toBeTruthy();
		}).toPass({ timeout: 10_000 });
		if (now!.result) {
			id = await start();
			continue;
		}
		const { type, tiles, letters } = await (await game.get(`/api/games/${id}/hint`)).json();
		if (tiles?.some(({ col }: { col: number }) => col === 14)) break;
		await game.post(`/api/games/${id}/moves`, { data: { type, tiles, letters } });
	}
	await page.goto(`/hra/${id}`);
	await more(page, 'Poradit slovo');
	await expect(page.locator('.badge.edge')).toBeVisible();
	const wider = () =>
		page.evaluate(
			() => document.documentElement.scrollWidth - document.documentElement.clientWidth
		);
	expect(await wider()).toBe(0);
	if (await wholeBoard(page).isVisible()) await wholeBoard(page).tap();
	await page.waitForTimeout(500);
	expect(await wider()).toBe(0);
});

test('Enter does not give the game up by mistake', async ({ browser }) => {
	const { page } = await signUp(browser);
	await startComputerGame(page, 'Střední');
	await more(page, 'Vzdát hru');
	const dialog = page.getByRole('dialog');
	await expect(dialog.getByRole('button', { name: 'Vzdát hru' })).toBeVisible();
	await page.keyboard.press('Enter');
	expect((await state(page)).result).toBeNull();
	await dialog.getByRole('button', { name: 'Vzdát hru' }).click();
	await dialog.getByRole('button', { name: 'Prohlédnout desku' }).click();
	await expect(page.locator('.opponent.active')).toContainText('výhra');
});
