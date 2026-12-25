import React, { useMemo, useState } from 'react';
import { Content } from 'csdm/ui/components/content';
import { useResolvedMatch, useSourceMatch } from './match-loader';

type WeaponCategory = 'all' | 'rifle' | 'sniper' | 'smg' | 'pistol' | 'heavy' | 'utility' | 'melee' | 'other';

function classifyWeapon(rawName: string): Exclude<WeaponCategory, 'all'> {
  const w = rawName.toLowerCase().replace(/^weapon_/, '');
  if (['ak47', 'm4a1', 'm4a1_silencer', 'm4a4', 'famas', 'galilar', 'aug', 'sg556'].some((k) => w.includes(k))) return 'rifle';
  if (['awp', 'ssg08', 'scar20', 'g3sg1'].some((k) => w.includes(k))) return 'sniper';
  if (['mp9', 'mac10', 'mp7', 'mp5sd', 'ump45', 'p90', 'bizon'].some((k) => w.includes(k))) return 'smg';
  if (['glock', 'usp', 'hkp2000', 'p250', 'fiveseven', 'tec9', 'cz75a', 'deagle', 'revolver', 'elite'].some((k) => w.includes(k))) return 'pistol';
  if (['nova', 'xm1014', 'mag7', 'sawedoff', 'm249', 'negev'].some((k) => w.includes(k))) return 'heavy';
  if (['hegrenade', 'inferno', 'molotov', 'incgrenade', 'flashbang', 'smokegrenade', 'decoy'].some((k) => w.includes(k))) return 'utility';
  if (['knife', 'bayonet', 'taser', 'zeus'].some((k) => w.includes(k))) return 'melee';
  return 'other';
}

const CATEGORY_LABELS: Record<WeaponCategory, string> = {
  all: 'All weapon types',
  rifle: 'Rifles',
  sniper: 'Snipers',
  smg: 'SMGs',
  pistol: 'Pistols',
  heavy: 'Shotguns & LMG',
  utility: 'Utility',
  melee: 'Melee & Zeus',
  other: 'Other',
};

type WeaponAggregate = {
  weaponName: string;
  category: Exclude<WeaponCategory, 'all'>;
  kills: number;
  headshotKills: number;
  hits: number;
  effectiveDamage: number;
  rawDamage: number;
  shots: number | null;
};

export function Weapons() {
  const detail = useSourceMatch();
  const { csdmMatch } = useResolvedMatch();
  const [roundFilter, setRoundFilter] = useState<string>('all');
  const [sideFilter, setSideFilter] = useState<string>('all');
  const [teamFilter, setTeamFilter] = useState<string>('all');
  const [playerFilter, setPlayerFilter] = useState<string>('all');
  const [categoryFilter, setCategoryFilter] = useState<WeaponCategory>('all');

  const headshotRecorded = useMemo(
    () => csdmMatch.kills.some((k) => k.isHeadshot) || csdmMatch.players.some((p) => p.headshotCount > 0),
    [csdmMatch.kills, csdmMatch.players],
  );
  const hitgroupRecorded = useMemo(
    () => csdmMatch.damages.some((d) => d.hitgroup > 0),
    [csdmMatch.damages],
  );

  const rows = useMemo<WeaponAggregate[]>(() => {
    const map = new Map<string, WeaponAggregate>();
    const sideNum = sideFilter === 'CT' ? 3 : sideFilter === 'T' ? 2 : null;
    const roundNum = roundFilter === 'all' ? null : Number(roundFilter);

    const ensure = (rawWeapon: string): WeaponAggregate => {
      const normalized = (rawWeapon || 'unknown').trim() || 'unknown';
      let item = map.get(normalized);
      if (!item) {
        item = {
          weaponName: normalized,
          category: classifyWeapon(normalized),
          kills: 0,
          headshotKills: 0,
          hits: 0,
          effectiveDamage: 0,
          rawDamage: 0,
          shots: csdmMatch.shotsRecorded ? 0 : null,
        };
        map.set(normalized, item);
      }
      return item;
    };

    for (const k of csdmMatch.kills) {
      if (!k.killerSteamId || (k.killerSide !== 0 && k.killerSide === k.victimSide)) continue;
      if (roundNum !== null && k.roundNumber !== roundNum) continue;
      if (sideNum !== null && k.killerSide !== sideNum) continue;
      if (teamFilter !== 'all' && k.killerTeamName !== teamFilter) continue;
      if (playerFilter !== 'all' && k.killerSteamId !== playerFilter) continue;
      const item = ensure(k.weaponName);
      item.kills += 1;
      if (k.isHeadshot) item.headshotKills += 1;
    }

    for (const d of csdmMatch.damages) {
      if (!d.attackerSteamId || (d.attackerSide !== 0 && d.attackerSide === d.victimSide)) continue;
      if (roundNum !== null && d.roundNumber !== roundNum) continue;
      if (sideNum !== null && d.attackerSide !== sideNum) continue;
      if (teamFilter !== 'all' && d.attackerTeamName !== teamFilter) continue;
      if (playerFilter !== 'all' && d.attackerSteamId !== playerFilter) continue;
      const item = ensure(d.weaponName);
      item.hits += 1;
      item.effectiveDamage += d.healthDamage;
      item.rawDamage += d.healthDamage + d.armorDamage;
    }

    if (csdmMatch.shotsRecorded) {
      for (const s of csdmMatch.shots) {
        if (roundNum !== null && s.roundNumber !== roundNum) continue;
        if (sideNum !== null && s.playerSide !== sideNum) continue;
        if (teamFilter !== 'all' && s.playerTeamName !== teamFilter) continue;
        if (playerFilter !== 'all' && s.playerSteamId !== playerFilter) continue;
        const item = ensure(s.weaponName);
        item.shots = (item.shots ?? 0) + 1;
      }
    }

    return [...map.values()]
      .filter((item) => categoryFilter === 'all' || item.category === categoryFilter)
      .sort((a, b) => b.kills - a.kills || b.effectiveDamage - a.effectiveDamage || a.weaponName.localeCompare(b.weaponName));
  }, [csdmMatch, roundFilter, sideFilter, teamFilter, playerFilter, categoryFilter]);

  const totals = useMemo(() => {
    let kills = 0;
    let hs = 0;
    let hits = 0;
    let damage = 0;
    let shots = 0;
    for (const r of rows) {
      kills += r.kills;
      hs += r.headshotKills;
      hits += r.hits;
      damage += r.effectiveDamage;
      shots += r.shots ?? 0;
    }
    return { kills, hs, hits, damage, shots };
  }, [rows]);

  const teamOptions = useMemo(
    () => [...new Set([csdmMatch.teamA.name, csdmMatch.teamB.name].filter(Boolean))],
    [csdmMatch.teamA.name, csdmMatch.teamB.name],
  );

  return (
    <Content>
      <div className="mb-12 flex flex-wrap items-end justify-between gap-12">
        <div>
          <h1 className="text-title">Weapons analysis</h1>
          <p className="mt-4 max-w-[760px] text-gray-700">
            Enemy eliminations, effective HP damage, and weapon-fire accuracy from recorded combat events. Team damage and self damage are excluded.
            {!hitgroupRecorded && ' Per-limb hitgroups were not recorded by this import and are not fabricated.'}
          </p>
        </div>
      </div>

      <div className="mb-16 grid grid-cols-2 gap-8 sm:grid-cols-5">
        <label className="flex flex-col gap-4 text-gray-700">
          Category
          <select aria-label="Weapon category" value={categoryFilter} onChange={(e) => setCategoryFilter(e.target.value as WeaponCategory)}
            className="rounded-4 border border-gray-400 bg-gray-75 p-8">
            {(Object.keys(CATEGORY_LABELS) as WeaponCategory[]).map((key) => (
              <option key={key} value={key}>{CATEGORY_LABELS[key]}</option>
            ))}
          </select>
        </label>
        <label className="flex flex-col gap-4 text-gray-700">
          Round
          <select aria-label="Round" value={roundFilter} onChange={(e) => setRoundFilter(e.target.value)}
            className="rounded-4 border border-gray-400 bg-gray-75 p-8">
            <option value="all">All rounds</option>
            {detail.rounds.map((r) => <option key={r.roundNumber} value={String(r.roundNumber)}>Round {r.roundNumber}</option>)}
          </select>
        </label>
        <label className="flex flex-col gap-4 text-gray-700">
          Side
          <select aria-label="Side" value={sideFilter} onChange={(e) => setSideFilter(e.target.value)}
            className="rounded-4 border border-gray-400 bg-gray-75 p-8">
            <option value="all">Both sides</option>
            <option value="CT">CT</option>
            <option value="T">T</option>
          </select>
        </label>
        <label className="flex flex-col gap-4 text-gray-700">
          Team
          <select aria-label="Team" value={teamFilter} onChange={(e) => setTeamFilter(e.target.value)}
            className="rounded-4 border border-gray-400 bg-gray-75 p-8">
            <option value="all">All teams</option>
            {teamOptions.map((t) => <option key={t} value={t}>{t}</option>)}
          </select>
        </label>
        <label className="flex flex-col gap-4 text-gray-700">
          Player
          <select aria-label="Player" value={playerFilter} onChange={(e) => setPlayerFilter(e.target.value)}
            className="rounded-4 border border-gray-400 bg-gray-75 p-8">
            <option value="all">All players</option>
            {detail.players.map((p) => <option key={p.steamid} value={p.steamid}>{p.name}</option>)}
          </select>
        </label>
      </div>

      <div className="mb-16 grid grid-cols-2 gap-12 sm:grid-cols-4">
        <div className="rounded-8 border border-gray-300 bg-gray-50 p-12">
          <div className="text-gray-700">Enemy kills</div>
          <div className="mt-4 text-subtitle tabular-nums">{totals.kills}</div>
        </div>
        <div className="rounded-8 border border-gray-300 bg-gray-50 p-12">
          <div className="text-gray-700">Effective HP damage</div>
          <div className="mt-4 text-subtitle tabular-nums">{totals.damage}</div>
        </div>
        <div className="rounded-8 border border-gray-300 bg-gray-50 p-12">
          <div className="text-gray-700">Shots fired</div>
          <div className="mt-4 text-subtitle tabular-nums">{csdmMatch.shotsRecorded ? totals.shots : 'Unavailable'}</div>
        </div>
        <div className="rounded-8 border border-gray-300 bg-gray-50 p-12">
          <div className="text-gray-700">Overall hit accuracy</div>
          <div className="mt-4 text-subtitle tabular-nums">
            {csdmMatch.shotsRecorded && totals.shots > 0
              ? `${Math.min(100, (totals.hits / totals.shots) * 100).toFixed(1)}%`
              : 'Unavailable'}
          </div>
        </div>
      </div>

      {rows.length === 0 ? (
        <p role="status" className="rounded-8 border border-gray-300 p-16 text-gray-700">
          No weapon combat events match the selected filters.
        </p>
      ) : (
        <div className="overflow-auto rounded-8 border border-gray-300">
          <table className="w-full text-left">
            <thead className="bg-gray-100">
              <tr>
                <th className="p-8">Weapon</th>
                <th className="p-8">Category</th>
                <th className="p-8 text-right">Kills</th>
                <th className="p-8 text-right">HS kills</th>
                <th className="p-8 text-right">HS%</th>
                <th className="p-8 text-right">Effective DMG</th>
                <th className="p-8 text-right">Hits</th>
                <th className="p-8 text-right">Shots</th>
                <th className="p-8 text-right">Accuracy</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => {
                const isFirearm = row.category !== 'utility' && row.category !== 'melee';
                const accuracy = row.shots !== null && isFirearm && row.shots > 0
                  ? `${Math.min(100, (row.hits / row.shots) * 100).toFixed(1)}%`
                  : row.shots === null ? 'Unavailable' : '—';
                const hsPct = headshotRecorded && row.kills > 0
                  ? `${((row.headshotKills / row.kills) * 100).toFixed(0)}%`
                  : headshotRecorded ? '0%' : 'Unavailable';
                return (
                  <tr key={row.weaponName} className="border-t border-gray-300">
                    <td className="p-8 font-medium">{row.weaponName}</td>
                    <td className="p-8 text-gray-700">{CATEGORY_LABELS[row.category]}</td>
                    <td className="p-8 text-right tabular-nums">{row.kills}</td>
                    <td className="p-8 text-right tabular-nums">{headshotRecorded ? row.headshotKills : 'Unavailable'}</td>
                    <td className="p-8 text-right tabular-nums">{hsPct}</td>
                    <td className="p-8 text-right tabular-nums">{row.effectiveDamage}</td>
                    <td className="p-8 text-right tabular-nums">{row.hits}</td>
                    <td className="p-8 text-right tabular-nums">{row.shots === null ? 'Unavailable' : isFirearm ? row.shots : '—'}</td>
                    <td className="p-8 text-right tabular-nums">{accuracy}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </Content>
  );
}
