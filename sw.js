const CACHE = "zakmes-v2";

const SKIP_CACHE = ["/onnxruntime/", "/models/"];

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

	// Let ONNX Runtime and model files go straight to network.
	// They're too large to cache in the SW and are browser-cached
	// by their own headers anyway.
	if (SKIP_CACHE.some((prefix) => url.pathname.startsWith(prefix))) {
		return;
	}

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