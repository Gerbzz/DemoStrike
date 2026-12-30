import { useCssVariableValue } from 'csdm/ui/hooks/use-css-variable-value';

// PWDS Spotify-Dark + Strike Orange chart palette (theme-aware across Dark & Light).
// Eliminates upstream indigo/purple (#6767ec) series colors while preserving full CSDM chart semantics.
export function useChartColors() {
  const labelTextColor = useCssVariableValue('--gray-800');
  const legendTextColor = useCssVariableValue('--gray-800');
  const titleTextColor = useCssVariableValue('--gray-800');
  const tooltipBackgroundColor = useCssVariableValue('--gray-75');
  const tooltipTextColor = useCssVariableValue('--gray-800');
  const tooltipBorderColor = useCssVariableValue('--gray-300');
  const seriesBackgroundColor = useCssVariableValue('--gray-300');
  const axisColor = useCssVariableValue('--gray-800');
  const splitLineColor = useCssVariableValue('--gray-300');
  const markLineColor = useCssVariableValue('--gray-400');
  const redColor = useCssVariableValue('--red-700');
  const greenColor = useCssVariableValue('--green-700');
  // Resolves to PWDS Strike Orange #f97316 in Dark and AA-high-contrast #c2410c in Light
  const accentColor = useCssVariableValue('--orange-500') || '#f97316';
  const teamA = useCssVariableValue('--color-ct') || '#60a5fa';
  const teamB = accentColor;

  return {
    labelTextColor,
    legendTextColor,
    titleTextColor,
    tooltipBackgroundColor,
    tooltipTextColor,
    tooltipBorderColor,
    seriesBackgroundColor,
    axisColor,
    splitLineColor,
    markLineColor,
    redColor,
    greenColor,
    accentColor,
    teamA,
    teamB,
  };
}
