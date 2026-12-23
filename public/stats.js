const clientId = '9b03c8eb85dd4df483c3ae097e6c39f0';
const redirect = location.origin + '/callback';
const status = document.querySelector('[role=status]');
const byId = id => document.getElementById(id);
const period = byId('period');
const base64url = bytes => btoa(String.fromCharCode(...bytes))
  .replaceAll('+', '-').replaceAll('/', '_').replaceAll('=', '');
const random = () => base64url(crypto.getRandomValues(new Uint8Array(32)));

byId('login').onclick = async () => {
  const verifier = random();
  const state = random();
  const hash = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));
  sessionStorage.setItem('spotify.pkce', JSON.stringify({ verifier, state }));
  const params = new URLSearchParams({
    client_id: clientId, response_type: 'code', redirect_uri: redirect, state,
    code_challenge_method: 'S256', code_challenge: base64url(new Uint8Array(hash)),
    scope: 'user-top-read user-read-recently-played'
  });
  location.assign('https://accounts.spotify.com/authorize?' + params);
};

function logout() {
  sessionStorage.removeItem('spotify.session');
  location.replace('/');
}
byId('logout').onclick = logout;

async function session() {
  if (location.pathname !== '/callback') {
    const saved = JSON.parse(sessionStorage.getItem('spotify.session'));
    if (saved?.expires > Date.now()) return saved.token;
    if (saved) {
      sessionStorage.removeItem('spotify.session');
      status.textContent = 'Session expired. Connect again to continue.';
    }
    return;
  }
  const params = new URLSearchParams(location.search);
  history.replaceState(null, '', '/');
  const pending = JSON.parse(sessionStorage.getItem('spotify.pkce'));
  sessionStorage.removeItem('spotify.pkce');
  if (!pending || params.get('state') !== pending.state || !params.get('code')) {
    status.textContent = 'Spotify login was canceled or expired. Please try again.';
    return;
  }
  const response = await fetch('https://accounts.spotify.com/api/token', {
    method: 'POST',
    body: new URLSearchParams({
      grant_type: 'authorization_code', client_id: clientId, redirect_uri: redirect,
      code: params.get('code'), code_verifier: pending.verifier
    })
  });
  if (!response.ok) throw new Error();
  const { access_token: token, expires_in } = await response.json();
  if (!token) throw new Error();
  sessionStorage.setItem('spotify.session', JSON.stringify({token, expires: Date.now() + expires_in * 1000}));
  return token;
}

function row(item) {
  const music = item.track ?? item;
  const li = document.createElement('li');
  const cover = (music.album ?? music).images?.at(-1);
  if (cover) {
    const img = document.createElement('img');
    img.src = cover.url;
    img.alt = '';
    li.append(img);
  }
  const link = document.createElement('a');
  link.textContent = music.name;
  if (music.external_urls?.spotify?.startsWith('https://open.spotify.com/')) {
    link.href = music.external_urls.spotify;
    link.target = '_blank';
    link.rel = 'noopener';
  }
  if (music.artists) {
    const artists = document.createElement('div');
    artists.textContent = music.artists.map(a => a.name).join(', ');
    link.append(artists);
  }
  li.append(link);
  if (item.played_at) {
    const time = document.createElement('time');
    time.dateTime = item.played_at;
    time.textContent = new Date(item.played_at).toLocaleString(undefined, {
      month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit'
    });
    li.append(time);
  }
  return li;
}

async function load(token, id, path, signal) {
  const list = byId(id);
  list.textContent = 'Loading…';
  try {
    const response = await fetch('https://api.spotify.com/v1/me/' + path, {
      headers: { Authorization: 'Bearer ' + token }, signal
    });
    if (response.status === 401) return logout();
    if (response.status === 429) {
      list.textContent = 'Spotify request limit reached. Try again later.';
      return;
    }
    if (!response.ok) throw new Error();
    const { items } = await response.json();
    if (signal?.aborted) return;
    list.replaceChildren(...items.map(row));
    if (!items.length) list.textContent = 'No listening data yet.';
  } catch {
    if (!signal?.aborted) list.textContent = 'Could not load this list. Refresh to retry.';
  }
}

session().then(token => {
  if (!token) return;
  byId('welcome').hidden = true;
  byId('logout').hidden = byId('stats').hidden = false;
  let rankings;
  period.onchange = () => {
    rankings?.abort();
    rankings = new AbortController();
    for (const id of ['tracks', 'artists']) {
      load(token, id, 'top/' + id + '?limit=10&time_range=' + period.value, rankings.signal);
    }
  };
  period.onchange();
  load(token, 'recent', 'player/recently-played?limit=50');
}).catch(() => {
  status.textContent = 'Could not sign in with Spotify. Please try again.';
});
