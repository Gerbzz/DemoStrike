import type { ChartOption } from 'csdm/ui/hooks/use-chart';
import { useUnixTimestampToHumanizedDate } from 'csdm/ui/hooks/use-unix-timestamp-to-humanized-date';
import type { Axis } from 'csdm/ui/player/charts/x-axis';
import { useChartColors } from 'csdm/ui/hooks/use-charts-colors';

function getTimeAxisTitle(axis: Axis): string {
  switch (axis) {
    case 'day':
      return 'Day';
    case 'month':
      return 'Month';
    case 'year':
      return 'Year';
    case 'match':
      return 'Match';
    default:
      return 'Day';
  }
}

function useGetTimeAxisLabel() {
  const unixTimestampToHumanizedDate = useUnixTimestampToHumanizedDate();

  const getTimeAxisLabel = (axis: Axis, timestamp: number, axisIndex: number) => {
    if (axis === 'match') {
      return String(axisIndex + 1);
    }

    const formatOptions: Intl.DateTimeFormatOptions = {
      year: 'numeric',
      month: axis === 'year' ? undefined : 'numeric',
      day: axis === 'day' ? 'numeric' : undefined,
    };

    return unixTimestampToHumanizedDate(timestamp, formatOptions);
  };

  return { getTimeAxisLabel };
}

type Options = {
  axis: Axis;
  title: string;
  minValue: number;
  maxValue: number;
  data: [string, number][];
  name: string;
  yLineParallelToXAxisValue: number;
};

// Swapped Player Graphs ECharts options: preserves authentic CS Demo Manager line-chart layout
// while replacing upstream indigo/purple (#6767ec) with theme-aware PWDS Strike Orange (#F97316 Dark / #C2410C Light).
export function usePlayerChartOptions({
  title,
  data,
  axis,
  minValue,
  maxValue,
  name,
  yLineParallelToXAxisValue,
}: Options) {
  const colors = useChartColors();
  const { getTimeAxisLabel } = useGetTimeAxisLabel();
  const xAxisTitle = getTimeAxisTitle(axis);
  const seriesColor = colors.accentColor || '#f97316';

  const options: ChartOption = {
    animationDuration: 200,
    zoomEnabled: true,
    grid: {
      left: 40,
      right: 40,
    },
    color: [seriesColor],
    title: {
      text: title,
      left: 'center',
      textStyle: {
        color: colors.titleTextColor,
        fontWeight: 500,
      },
    },
    tooltip: {
      trigger: 'axis',
      backgroundColor: colors.tooltipBackgroundColor,
      borderColor: colors.tooltipBorderColor,
      textStyle: {
        color: colors.tooltipTextColor,
      },
    },
    xAxis: {
      name: xAxisTitle,
      type: 'category',
      axisTick: {
        alignWithLabel: true,
      },
      axisLabel: {
        color: colors.axisColor,
        formatter: (timestamp: string, index: number) => {
          return getTimeAxisLabel(axis, Number(timestamp), index);
        },
      },
      axisPointer: {
        label: {
          formatter: ({ value, seriesData }) => {
            return getTimeAxisLabel(axis, value as number, seriesData[0].dataIndex);
          },
        },
      },
      axisLine: {
        lineStyle: {
          color: colors.axisColor,
        },
      },
      splitLine: {
        show: false,
      },
    },
    yAxis: {
      name,
      min: minValue,
      max: maxValue,
      type: 'value',
      splitLine: {
        lineStyle: {
          color: colors.splitLineColor,
        },
      },
      axisTick: {
        show: true,
      },
      axisLabel: {
        color: colors.axisColor,
      },
      axisLine: {
        lineStyle: {
          color: colors.axisColor,
        },
      },
    },
    dataZoom: {
      type: 'inside',
      filterMode: 'none',
      zoomOnMouseWheel: 'shift',
      zoomLock: true,
    },
    series: [
      {
        data,
        name,
        type: 'line',
        symbolSize: [7, 7],
        itemStyle: {
          color: seriesColor,
        },
        lineStyle: {
          color: seriesColor,
          width: 2.5,
        },
        label: { show: true, color: colors.labelTextColor },
        markLine: {
          silent: true,
          symbol: 'none',
          lineStyle: {
            color: colors.markLineColor,
          },
          data: [
            {
              yAxis: yLineParallelToXAxisValue,
              label: {
                color: colors.labelTextColor,
              },
              symbolOffset: 0,
            },
          ],
        },
      },
    ],
  };

  return options;
}
