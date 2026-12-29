import React from 'react';
import { Link, useParams } from 'react-router';
import { Content } from 'csdm/ui/components/content';

function MatchCaptureRedirect() {
  const { checksum } = useParams();
  return (
    <Content>
      <div className="ds-surface flex max-w-[560px] flex-col gap-y-12 p-24" role="status">
        <h1 className="text-title text-gray-900">Use Capture Queue &amp; Grenade Finder</h1>
        <p className="text-gray-700">
          Stage 3-take HLAE captures from Grenade Finder or Utility, and manage running batches or FilmStrike handoffs in the Capture Queue.
        </p>
        <div className="flex flex-wrap gap-8 pt-4">
          <Link to={`/matches/${checksum ?? ''}/grenades/finder`} className="ds-btn-strike no-underline">
            Open Grenade Finder
          </Link>
          <Link to="/videos" className="ds-btn-secondary no-underline">
            Open Capture Queue
          </Link>
          <Link to={`/matches/${checksum ?? ''}`} className="ds-btn-ghost no-underline">
            Back to Match Overview
          </Link>
        </div>
      </div>
    </Content>
  );
}

export const MatchHeatmap = MatchCaptureRedirect;
export const MatchDuels = MatchCaptureRedirect;
export const OpeningDuelsStats = MatchCaptureRedirect;
export const OpeningDuelsMapLoader = MatchCaptureRedirect;
export const PlayersDuelsMatrix = MatchCaptureRedirect;
export const Weapons = MatchCaptureRedirect;
export const Viewer2DLoader = MatchCaptureRedirect;
export const VideoLoader = MatchCaptureRedirect;
export const ChatMessages = MatchCaptureRedirect;
export const Economy = MatchCaptureRedirect;
export const GrenadesFinderLoader = MatchCaptureRedirect;
