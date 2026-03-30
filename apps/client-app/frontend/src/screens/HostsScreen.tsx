import React from 'react';

export default function HostsScreen({
  hosts,
  hostEndpoint,
  onAutoDetect,
  onPair,
}: {
  hosts: string[];
  hostEndpoint: string;
  onAutoDetect: () => Promise<void>;
  onPair: () => Promise<void>;
}) {
  return (
    <section>
      <h2 style={{ margin: 0 }}>Hosts / Devices</h2>

      <div style={{ marginTop: 14, padding: 12, border: '1px solid #e5e7eb', borderRadius: 10 }}>
        <div style={{ fontWeight: 700 }}>Host endpoint</div>
        <div style={{ color: '#6b7280', marginTop: 6, wordBreak: 'break-word' }}>{hostEndpoint}</div>

        <div style={{ marginTop: 10, display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button onClick={onAutoDetect}>Auto-detect Tailscale</button>
          <button onClick={onPair}>Pair now</button>
        </div>
      </div>

      <div style={{ marginTop: 12 }}>
        {hosts.length === 0 ? <div>No hosts yet.</div> : null}
        {hosts.map((h) => (
          <div key={h} style={{ padding: 8, border: '1px solid #e5e7eb', borderRadius: 8, marginBottom: 8 }}>
            {h}
          </div>
        ))}
      </div>
    </section>
  );
}
