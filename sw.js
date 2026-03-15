const CACHE = "zakmes-v1";

self.addEventListener("install", () => {
	self.skipWaiting();
});

self.addEventListener("activate", (e) => {
	e.waitUntil(
		caches.keys().then((names) =>
			Promise.all(
				names.filter((n) => n !== CACHE).map((n) => caches.delete(n))
			)
		)
	);
});

self.addEventListener("fetch", (e) => {
	if (e.request.method !== "GET") return;

	const url = new URL(e.request.url);

	e.respondWith(
		fetch(e.request)
			.then((res) => {
				// Only cache successful responses
				if (res.ok) {
					const clone = res.clone();
					caches.open(CACHE).then((c) => c.put(e.request, clone));
				}
				return res;
			})
			.catch(() => caches.match(e.request))
	);
});