// Shows notifications when the app is closed. It doesn't keep any files, the game needs the server.
const worker = globalThis as unknown as ServiceWorkerGlobalScope;

type Message = { title: string; body: string; url: string; tag: string; waiting?: number };

worker.addEventListener('install', () => void worker.skipWaiting());
worker.addEventListener('activate', (event) => event.waitUntil(worker.clients.claim()));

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
