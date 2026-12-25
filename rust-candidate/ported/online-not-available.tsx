import React from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';

function NotAvailableCard({ title, detail }: { title: string; detail: string }) {
  return (
    <Content>
      <div className="flex max-w-[600px] flex-col gap-y-12 rounded-8 border border-gray-300 bg-gray-50 p-24" role="status">
        <h1 className="text-title">{title}</h1>
        <p className="text-gray-700">{detail}</p>
        <div className="flex flex-wrap gap-12 pt-4">
          <Link to="/matches" className="text-blue-600 underline">Go to Matches</Link>
          <Link to="/demos" className="text-blue-600 underline">Browse Local Demos</Link>
          <Link to="/players" className="text-blue-600 underline">Players</Link>
          <Link to="/teams" className="text-blue-600 underline">Teams</Link>
        </div>
      </div>
    </Content>
  );
}

export function OnlineFeatureNotAvailable() {
  return (
    <NotAvailableCard
      title="Online integrations are not available in DemoStrike"
      detail="DemoStrike runs 100% locally against your SQLite demo library without FACEIT, 5EPlay, Renown, Valve matchmaking downloaders, or Steam VAC ban polling. Import local .dem files from Matches or Demos."
    />
  );
}

export function SearchNotAvailableYet() {
  return (
    <NotAvailableCard
      title="Cross-match finder is not available yet"
      detail="Global multi-kill and clutch search across matches has not been ported to the unified SQLite backend yet. Use Matches, Players, Teams, or per-match Grenade Finder in the meantime."
    />
  );
}

export function PlayerRankNotAvailable() {
  return (
    <NotAvailableCard
      title="Online matchmaking rank history is not available"
      detail="DemoStrike does not poll online matchmaking rank histories. Per-match combat, utility, maps, and heatmap analytics remain available on the other player tabs."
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
