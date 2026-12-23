import {TestBed} from '@angular/core/testing';
import {provideRouter, UrlTree} from '@angular/router';
import {describe, expect, it} from 'vitest';
import {spotifyProhibitedFeatureGuard, spotifyRestrictedFeatureGuard} from './spotify-policy-gate';

describe('Spotify feature guards', () => {
  const run = (guard: typeof spotifyProhibitedFeatureGuard) => {
    TestBed.configureTestingModule({providers: [provideRouter([])]});
    return TestBed.runInInjectionContext(() => guard(null as never, null as never));
  };

  it('sends withdrawn features back to the playlists with a notice', () => {
    expect(String(run(spotifyProhibitedFeatureGuard) as UrlTree)).toBe('/playlists?notice=feature-withdrawn');
  });

  it('keeps top songs and history reachable', () => {
    expect(run(spotifyRestrictedFeatureGuard)).toBe(true);
  });
});
