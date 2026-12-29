import React from 'react';
import type { DemoSource } from 'csdm/common/types/counter-strike';
import { useGetDemoSourceName } from 'csdm/ui/demos/use-demo-sources';
import type { CellProps } from 'csdm/ui/components/table/table-types';

type Props = CellProps<{ source: DemoSource }>;

// Replaces upstream file:///sources/*.png requests (blocked by WebView2/CSP)
// with crisp, high-contrast local text badges.
export function SourceCell({ data }: Props) {
  const { source } = data;
  const getDemoSourceName = useGetDemoSourceName();
  const label = getDemoSourceName(source) || 'Local';

  return (
    <span className="ds-pill ds-mono mx-auto inline-flex max-w-full truncate text-[11px]" title={label}>
      {label}
    </span>
  );
}
