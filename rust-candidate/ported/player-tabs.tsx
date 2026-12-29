import React from 'react';
import { TabLinks } from 'csdm/ui/components/tabs/tab-links';
import { TabLink } from 'csdm/ui/components/tabs/tab-link';
import { RoutePath } from 'csdm/ui/routes-paths';

// Shows only tabs backed by real local SQLite data (omits online Rank history and unrecorded Aim sprays).
export function PlayerTabs() {
  return (
    <TabLinks>
      <TabLink url="">Overview</TabLink>
      <TabLink url={RoutePath.PlayerCharts}>Graphs</TabLink>
      <TabLink url={RoutePath.PlayerMaps}>Maps</TabLink>
      <TabLink url={RoutePath.PlayerHeatmap}>Heatmap</TabLink>
      <TabLink url={RoutePath.PlayerMatches}>Matches</TabLink>
    </TabLinks>
  );
}
