"""Run against serve.py with Python Playwright and Chromium installed."""
from urllib.parse import parse_qs, urlsplit
from playwright.sync_api import sync_playwright, expect
from shutil import which

origin = "http://127.0.0.1:4200"
track = {"name": "Test track", "artists": [{"name": "Artist"}]}


def api(route):
    request = route.request
    assert request.headers["authorization"] == "Bearer mock"
    if "recently-played" in request.url:
        items = [{"track": track, "played_at": "2026-01-01T10:00:00Z"}]
    elif "long_term" in request.url:
        items = []
    elif "top/artists" in request.url:
        items = track["artists"]
    else:
        items = [track]
    route.fulfill(json={"items": items})


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("google-chrome") or which("chromium"))
    page = browser.new_page()
    page.route("https://accounts.spotify.com/authorize**", lambda r: r.fulfill(body="Spotify"))
    page.route("https://accounts.spotify.com/api/token",
               lambda r: r.fulfill(json={"access_token": "mock", "expires_in": 3600}))
    page.route("https://api.spotify.com/**", api)
    page.goto(origin + "/callback?state=bad&code=x")
    expect(page.get_by_role("status")).to_contain_text("expired")
    page.click("#login")
    page.wait_for_url("https://accounts.spotify.com/authorize**")
    query = parse_qs(urlsplit(page.url).query)
    assert query["code_challenge_method"] == ["S256"]
    assert query["redirect_uri"] == [origin + "/callback"]
    page.goto(origin + "/callback?code=x&state=" + query["state"][0])
    expect(page.locator("#tracks")).to_contain_text("Test track")
    expect(page.locator("#artists")).to_have_text("Artist")
    expect(page.locator("#recent time")).to_have_count(1)
    page.select_option("#period", "long_term")
    expect(page.locator("#tracks")).to_contain_text("No listening data")
    expect(page.locator("#recent")).to_contain_text("Test track")
    page.reload()
    expect(page.locator("#tracks li")).to_have_count(1)
    page.click("#logout")
    expect(page.locator("#login")).to_be_visible()
    browser.close()
