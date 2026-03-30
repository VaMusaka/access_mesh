import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export default function ServicesScreen({ services }: { services: string[] }) {
  const [sessions, setSessions] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);

  const start = async (serviceId: string) => {
    try {
      setError(null);
      const sessionId = await invoke<string>('accessmesh_start', { serviceId });
      setSessions((prev) => ({ ...prev, [serviceId]: sessionId }));
    } catch (e: any) {
      setError(e?.toString?.() ?? 'failed');
    }
  };

  const stop = async (serviceId: string) => {
    try {
      setError(null);
      const sessionId = sessions[serviceId];
      if (!sessionId) return;
      await invoke('accessmesh_stop', { sessionId });
      setSessions((prev) => {
        const next = { ...prev };
        delete next[serviceId];
        return next;
      });
    } catch (e: any) {
      setError(e?.toString?.() ?? 'failed');
    }
  };

  return (
    <section>
      <h2 style={{ margin: 0 }}>Services</h2>
      <div style={{ marginTop: 12 }}>
        {services.length === 0 ? <div>No services yet.</div> : null}
        {services.map((s) => (
          <div key={s} style={{ padding: 8, border: '1px solid #e5e7eb', borderRadius: 8, marginBottom: 8 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', gap: 12, alignItems: 'center' }}>
              <div>
                <div style={{ fontWeight: 600 }}>{s}</div>
                {sessions[s] ? <div style={{ color: '#6b7280', marginTop: 4 }}>Session: {sessions[s]}</div> : null}
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                {!sessions[s] ? (
                  <button onClick={() => start(s)}>Start</button>
                ) : (
                  <button onClick={() => stop(s)}>Stop</button>
                )}
              </div>
            </div>
          </div>
        ))}
      </div>
      {error ? <div style={{ color: '#b91c1c', marginTop: 12 }}>{error}</div> : null}
    </section>
  );
}
