// Shows notifications when the app is closed and keeps its files, so that it starts at once and
// even without a connection. The data always come from the server.
import { version } from '$app/env';
import { immutable } from '$app/manifest';

const worker = globalThis as unknown as ServiceWorkerGlobalScope;

type Message = { title: string; body: string; url: string; tag: string; waiting?: number };

const PREFIX = 'app-';
const CACHE = PREFIX + version;
/** Every address of the app is this page. */
const PAGE = '/';
/** A slow connection gets the kept page after this many milliseconds. */
const PATIENCE = 2500;

/** Fonts wait until they are needed, most of them are for other alphabets. */
const files = immutable.filter(({ path }) => !path.endsWith('.woff2'));

worker.addEventListener('install', (event) => {
	void worker.skipWaiting();
	const keep = async () => (await caches.open(CACHE)).addAll([PAGE, ...files.map(address)]);
	// without the files the app works too, only not offline
	event.waitUntil(keep().catch(() => {}));
});

worker.addEventListener('activate', (event) => event.waitUntil(activate()));

async function activate() {
	// an app that is still open may need files of the previous version
	const names = await caches.keys();
	const older = names.filter((name) => name.startsWith(PREFIX) && name !== CACHE);
	await Promise.all(older.slice(0, -1).map((name) => caches.delete(name)));
	await worker.clients.claim();
}

const address = ({ path }: { path: string }) => new URL(path, worker.location.origin).pathname;

worker.addEventListener('fetch', (event) => {
	const { request } = event;
	const { origin, pathname } = new URL(request.url);
	if (request.method !== 'GET' || origin !== worker.location.origin) return;
	if (pathname.startsWith('/api/')) return;
	if (request.mode === 'navigate') event.respondWith(page(request));
	else if (pathname.startsWith('/_app/immutable/')) event.respondWith(file(request));
});

/** The newest page if it comes soon, otherwise the kept one. */
async function page(request: Request): Promise<Response> {
	const fresh = fetch(request);
	const late = new Promise<undefined>((resolve) => setTimeout(resolve, PATIENCE));
	const response = await Promise.race([fresh, late]).catch(() => undefined);
	if (response?.ok) return response;
	return (await caches.match(PAGE, { cacheName: CACHE })) ?? fresh;
}

/** Built files never change, their names do. */
async function file(request: Request): Promise<Response> {
	const known = await caches.match(request);
	if (known) return known;
	const response = await fetch(request);
	if (response.ok && response.headers.get('content-type') !== 'text/html') {
		const copy = response.clone();
		await (await caches.open(CACHE)).put(request, copy).catch(() => {});
	}
	return response;
}

worker.addEventListener('push', (event) => {
	const { title, body, url, tag, waiting }: Message = event.data!.json();
	// a newer message about the same game replaces the old one, but not silently
	const options = { body, tag, renotify: true, icon: '/icon-192.png', data: url };
	const shown = worker.registration.showNotification(title, options);
	const badge = worker.navigator.setAppBadge?.(waiting).catch(() => {});
	event.waitUntil(Promise.all([shown, badge]));
});

worker.addEventListener('notificationclick', (event) => {
	event.notification.close();
	event.waitUntil(open(event.notification.data));
});

async function open(url: string) {
	const [client] = await worker.clients.matchAll({ type: 'window' });
	if (!client) return worker.clients.openWindow(url);
	await client.focus();
	client.postMessage({ open: url });
}
