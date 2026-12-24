// Opens Analytify without a connection. Saves only the app itself, never answers from Spotify or
// personal data. Has to be JavaScript, because browsers start a worker from such a file.
const STORE = "analytify-app";
const FILE = /assets\/[\w.-]+\.(?:js|wasm)/g;

self.addEventListener("install", (event) => {
  event.waitUntil(load("/").then(save).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil((async () => {
    // Left behind by the previous Analytify app.
    for (const name of await caches.keys()) {
      if (name.startsWith("ngsw:")) await caches.delete(name);
    }
    await self.clients.claim();
  })());
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin) return;
  if (request.mode === "navigate") event.respondWith(page(event));
  else if (url.pathname.startsWith("/assets/")) event.respondWith(file(request));
});

// The server comes first, so a new version shows at once. Every address gets the same page.
async function page(event) {
  try {
    const answer = await fetch(event.request);
    if (answer.ok && isPage(answer)) event.waitUntil(update(answer.clone()));
    if (answer.status < 500) return answer;
  } catch {
    // No connection.
  }
  return (await caches.match("/", { cacheName: STORE })) ?? Response.error();
}

// The name of a file changes with its content, so a saved one is never out of date.
async function file(request) {
  return (await caches.match(request.url, { cacheName: STORE })) ?? fetch(request);
}

let running = Promise.resolve();
function update(answer) {
  // One after the other. A version that can't be loaded completely changes nothing.
  running = running.then(() => save(answer)).catch(() => {});
  return running;
}

// Saves the page last and removes old files after that. Whenever this stops, the saved page and its
// files belong together.
async function save(answer) {
  const html = await answer.text();
  const store = await caches.open(STORE);
  const saved = await store.match("/");
  if (saved && (await saved.text()) === html) return;

  const files = new Map([["/", new Response(html, { headers: answer.headers })]]);
  const add = async (text) => {
    for (const name of new Set(text.match(FILE))) {
      if (!files.has(`/${name}`)) files.set(`/${name}`, await load(`/${name}`));
    }
  };
  await add(html);
  for (const [name, script] of [...files]) {
    if (name.endsWith(".js")) await add(await script.clone().text());
  }
  if (![...files.keys()].some((name) => name.endsWith(".wasm"))) {
    throw new Error("The app names its files differently than expected.");
  }
  for (const [name, content] of [...files].reverse()) await store.put(name, content);
  for (const old of await store.keys()) {
    if (!files.has(new URL(old.url).pathname)) await store.delete(old);
  }
}

async function load(address) {
  const answer = await fetch(address, { cache: "no-cache" });
  // The server answers with the page when a file is gone.
  if (!answer.ok || isPage(answer) !== (address === "/")) throw new Error(`${address} is missing`);
  return answer;
}

function isPage(answer) {
  return (answer.headers.get("content-type") ?? "").startsWith("text/html");
}
