import React from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';

function OfflineScopeCard({ title, detail }: { title: string; detail: string }) {
  return (
    <Content>
      <div className="ds-surface flex max-w-[600px] flex-col gap-y-12 p-24" role="status">
        <h1 className="text-title text-gray-900">{title}</h1>
        <p className="text-gray-700">{detail}</p>
        <div className="flex flex-wrap gap-8 pt-4">
          <Link to="/matches" className="ds-btn-strike no-underline">Go to Matches</Link>
          <Link to="/demos" className="ds-btn-secondary no-underline">Browse Demo Folders</Link>
          <Link to="/players" className="ds-btn-secondary no-underline">Players</Link>
          <Link to="/teams" className="ds-btn-secondary no-underline">Teams</Link>
        </div>
      </div>
    </Content>
  );
}

export function OnlineFeatureNotAvailable() {
  return (
    <OfflineScopeCard
      title="Offline-only workspace"
      detail="DemoStrike works 100% locally against your SQLite demo library without third-party match downloaders or online ban polling. Import local .dem files from Matches or Demo folders."
    />
  );
}

export function SearchNotAvailableYet() {
  return (
    <OfflineScopeCard
      title="Use per-match and directory filters"
      detail="Filter matches, players, teams, and grenade throws directly from Matches, Players, Teams, or per-match Grenade Finder."
    />
  );
}

export function PlayerRankNotAvailable() {
  return (
    <OfflineScopeCard
      title="Local player analytics"
      detail="Online matchmaking rank history is not polled in offline DemoStrike. Combat stats, graphs, maps, heatmaps, and match history are available on the other player tabs."
    />
  );
}

export const Downloads = OnlineFeatureNotAvailable;
export const LastMatchesLoader = OnlineFeatureNotAvailable;
export const LastMatches = OnlineFeatureNotAvailable;
export const FiveEPlayLastMatches = OnlineFeatureNotAvailable;
export const PendingDownloads = OnlineFeatureNotAvailable;
export const BanStats = OnlineFeatureNotAvailable;
export const DownloadSettings = OnlineFeatureNotAvailable;
export const BanSettings = OnlineFeatureNotAvailable;
export const IntegrationsSettings = OnlineFeatureNotAvailable;
export const Search = SearchNotAvailableYet;
export const PlayerRank = PlayerRankNotAvailable;
