import React, { useCallback, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Content } from 'csdm/ui/components/content';
import { Button } from 'csdm/ui/components/buttons/button';
import { describe, invoke, libraryPathKey, matchRouteKey } from './match-data';
import type { RenderJobRecord } from './csdm-types';

export function Videos() {
  const [jobs, setJobs] = useState<RenderJobRecord[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string>('');

  const loadJobs = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const libraryPath = localStorage.getItem(libraryPathKey) || null;
      const result = await invoke<RenderJobRecord[]>('csdm_list_utility_capture_jobs', { libraryPath });
      setJobs(Array.isArray(result) ? result : []);
    } catch (failure) {
      setError(describe(failure));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadJobs();
  }, [loadJobs]);

  return (
    <Content>
      <div className="mb-16 flex flex-wrap items-end justify-between gap-12">
        <div>
          <h1 className="text-title">Capture queue</h1>
          <p className="mt-4 max-w-[760px] text-gray-700">
            CsThrowBack 3-take utility capture jobs queued from Match Utility and Grenade Finder (`player_pov`, `third_person_reference`, `projectile`).
          </p>
        </div>
        <Button onClick={() => void loadJobs()}>Refresh queue</Button>
      </div>

      {error && <p role="alert" className="mb-12 rounded border border-red-400 p-8 text-red-700">{error}</p>}

      {loading ? (
        <p role="status" className="text-gray-700">Loading queued capture jobs...</p>
      ) : jobs.length === 0 ? (
        <div role="status" className="rounded-8 border border-gray-300 bg-gray-50 p-24">
          <h2 className="text-subtitle">No utility capture jobs queued</h2>
          <p className="mt-8 max-w-[640px] text-gray-700">
            Open any match in your DemoStrike managed library, navigate to <strong>Utility</strong> or <strong>Grenade finder</strong>, and click <strong>Queue for Capture</strong> to stage 3-take utility recordings.
          </p>
          <Link to="/matches" className="mt-12 inline-block text-blue-600 underline">Go to Matches</Link>
        </div>
      ) : (
        <div className="overflow-auto rounded-8 border border-gray-300">
          <table className="w-full text-left">
            <thead className="bg-gray-100">
              <tr>
                <th className="p-8">Job</th>
                <th className="p-8">Status</th>
                <th className="p-8 text-right">Throws</th>
                <th className="p-8">Event IDs</th>
                <th className="p-8">Output directory</th>
                <th className="p-8">Created</th>
              </tr>
            </thead>
            <tbody>
              {jobs.map((job) => (
                <tr key={job.id} className="border-t border-gray-300">
                  <td className="p-8 font-medium tabular-nums">#{job.id}</td>
                  <td className="p-8 uppercase">{job.status}</td>
                  <td className="p-8 text-right tabular-nums">{job.eventIds.length}</td>
                  <td className="p-8 text-small tabular-nums text-gray-700">
                    {job.eventIds.slice(0, 5).join(', ')}{job.eventIds.length > 5 ? '…' : ''}
                  </td>
                  <td className="p-8 break-all text-small text-gray-700 select-text">{job.outputDir}</td>
                  <td className="p-8 text-small text-gray-700">{job.createdAt}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Content>
  );
}
