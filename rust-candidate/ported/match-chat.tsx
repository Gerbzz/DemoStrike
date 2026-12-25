import React from 'react';
import { Content } from 'csdm/ui/components/content';
import { useResolvedMatch } from './match-loader';

function sideLabel(side: number): string {
  if (side === 3) return 'CT';
  if (side === 2) return 'T';
  return 'Spec';
}

export function ChatMessages() {
  const { csdmMatch } = useResolvedMatch();
  const messages = csdmMatch.chatMessages;

  return (
    <Content>
      <h1 className="text-title">Chat messages</h1>
      <p className="mt-4 max-w-[760px] text-gray-700">
        In-game text chat recorded from demo usermessages when available.
      </p>
      {messages.length === 0 ? (
        <div role="status" className="mt-16 rounded-8 border border-gray-300 bg-gray-50 p-20 text-gray-700">
          <h2 className="text-subtitle text-gray-900">Chat messages are not available for this import</h2>
          <p className="mt-8 max-w-[640px]">
            No text chat events were recorded in this match library entry. Tier-1 native demo imports focus on combat, economy, utility trajectories, and 2D replay positions.
          </p>
        </div>
      ) : (
        <div className="mt-16 overflow-auto rounded-8 border border-gray-300">
          <table className="w-full text-left">
            <thead className="bg-gray-100">
              <tr>
                <th className="p-8">Round</th>
                <th className="p-8">Tick</th>
                <th className="p-8">Player</th>
                <th className="p-8">Side</th>
                <th className="p-8">State</th>
                <th className="p-8">Message</th>
              </tr>
            </thead>
            <tbody>
              {messages.map((msg) => (
                <tr key={msg.id} className="border-t border-gray-300">
                  <td className="p-8 tabular-nums">{msg.roundNumber}</td>
                  <td className="p-8 tabular-nums">{msg.tick}</td>
                  <td className="p-8 font-medium">{msg.senderName || msg.senderSteamId}</td>
                  <td className="p-8">{sideLabel(msg.senderSide)}</td>
                  <td className="p-8 text-gray-700">{msg.senderIsAlive ? 'Alive' : 'Dead'}</td>
                  <td className="p-8 select-text">{msg.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Content>
  );
}
