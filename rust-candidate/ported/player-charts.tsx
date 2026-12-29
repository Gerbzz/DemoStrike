import React, { useState } from 'react';
import type { Axis } from 'csdm/ui/player/charts/x-axis';
import { XAxis } from 'csdm/ui/player/charts/x-axis';
import { Content } from 'csdm/ui/components/content';
import { HeadshotPercentageChart } from 'csdm/ui/player/charts/headshot-percentage-chart';
import { KillDeathRatioChart } from 'csdm/ui/player/charts/kill-death-ratio-chart';
import { AverageDamagePerRoundChart } from 'csdm/ui/player/charts/average-damage-per-round-chart';
import { ActionBar } from 'csdm/ui/components/action-bar';
import { MatchCountChart } from '../upstream/cs-demo-manager/src/ui/player/charts/match-count-chart';
import { ClutchWonPercentageChart } from '../upstream/cs-demo-manager/src/ui/player/charts/clutch-won-percentage-chart';

// Offline-only Player Graphs: retains all 5 real local SQLite charts and omits
// permanently empty CompetitiveRankRepartitionChart & PremierRankRepartitionChart.
export function PlayerCharts() {
  const [axis, setAxisX] = useState<Axis>('day');

  return (
    <>
      <ActionBar
        start={
          <XAxis
            selectedAxis={axis}
            onChange={(nextAxis: Axis) => {
              setAxisX(nextAxis);
            }}
          />
        }
      />
      <Content>
        <div className="flex flex-wrap gap-12">
          <MatchCountChart axis={axis} />
          <HeadshotPercentageChart axis={axis} />
        </div>
        <div className="flex flex-wrap gap-12">
          <KillDeathRatioChart axis={axis} />
          <AverageDamagePerRoundChart axis={axis} />
        </div>
        <div className="flex flex-wrap gap-12">
          <ClutchWonPercentageChart axis={axis} />
        </div>
      </Content>
    </>
  );
}
