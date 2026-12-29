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
      <h1 className="text-title text-gray-900">Chat messages</h1>
      <p className="mt-4 max-w-[740px] text-gray-700">
        In-game text chat recorded from demo usermessages when present in the demo stream.
      </p>
      {messages.length === 0 ? (
        <div role="status" className="ds-surface mt-16 p-20 text-gray-700">
          <h2 className="text-subtitle text-gray-900">No chat messages recorded</h2>
          <p className="mt-6 max-w-[620px]">
            This demo file does not contain recorded in-game text chat entries. Combat, economy, utility, and 2D replay streams remain available on the other tabs.
          </p>
        </div>
      ) : (
        <div className="mt-16 overflow-auto rounded-8 border border-gray-300 bg-gray-100">
          <table className="w-full text-left">
            <thead>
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
                  <td className="p-8 tabular-nums text-gray-900">R{msg.roundNumber}</td>
                  <td className="ds-mono p-8 text-caption text-gray-700">{msg.tick}</td>
                  <td className="p-8 font-medium text-gray-900">{msg.senderName || msg.senderSteamId}</td>
                  <td className="p-8 text-gray-800">{sideLabel(msg.senderSide)}</td>
                  <td className="p-8 text-gray-700">{msg.senderIsAlive ? 'Alive' : 'Dead'}</td>
                  <td className="p-8 text-gray-900">{msg.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Content>
  );
}
