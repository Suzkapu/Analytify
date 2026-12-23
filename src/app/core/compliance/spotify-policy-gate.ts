import {CanActivateFn, Router, UrlTree} from '@angular/router';
import {inject} from '@angular/core';

// Spotify Developer Policy version reviewed: effective 15 May 2025.
// The operator has explicitly chosen to expose these features while issue #96
// tracks the still-missing written Spotify determination. This reference is an
// operator decision record, not a claim that Spotify approved the features.
export const SPOTIFY_RESTRICTED_FEATURES_APPROVAL_REFERENCE: string | null =
  'operator-enabled-pending-spotify-determination-2026-09-25';
export const SPOTIFY_RESTRICTED_FEATURES_ENABLED =
  SPOTIFY_RESTRICTED_FEATURES_APPROVAL_REFERENCE !== null;

// Withdrawn by the operator on 23 December 2026 because the Developer Policy
// effective 7 January 2027 rules them out: Song League, genre shares, playlist
// analysis and ranking comparison. The approval reference above does not
// re-enable them.
export const SPOTIFY_PROHIBITED_FEATURES_ENABLED: boolean = false;

export const spotifyRestrictedFeatureGuard: CanActivateFn = () => {
  return SPOTIFY_RESTRICTED_FEATURES_ENABLED || redirectToPlaylists('spotify-policy-restricted');
};

export const spotifyProhibitedFeatureGuard: CanActivateFn = () => {
  return SPOTIFY_PROHIBITED_FEATURES_ENABLED || redirectToPlaylists('feature-withdrawn');
};

function redirectToPlaylists(notice: string): UrlTree {
  return inject(Router).createUrlTree(['/playlists'], {queryParams: {notice}});
}
