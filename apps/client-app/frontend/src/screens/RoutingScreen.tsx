import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export default function RoutingScreen() {
  const [routes, setRoutes] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const run = async () => {
      try {
        setError(null);
        const r = await invoke<string[]>('accessmesh_routes');
        setRoutes(r);
      } catch (e: any) {
        setError(e?.toString?.() ?? 'failed');
      }
    };
    run();
  }, []);

  return (
    <section>
      <h2 style={{ margin: 0 }}>Routes</h2>
      {routes.length === 0 ? (
        <p style={{ color: '#6b7280', marginTop: 12 }}>No routes yet.</p>
      ) : null}
      {routes.map((r) => (
        <div
          key={r}
          style={{ padding: 8, border: '1px solid #e5e7eb', borderRadius: 8, marginBottom: 8, marginTop: 10 }}
        >
          {r}
        </div>
      ))}
      {error ? <div style={{ color: '#b91c1c', marginTop: 12 }}>{error}</div> : null}
    </section>
  );
}
