import React, { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import HostsScreen from './screens/HostsScreen';
import ServicesScreen from './screens/ServicesScreen';
import RoutingScreen from './screens/RoutingScreen';
import AuditScreen from './screens/AuditScreen';

type Tab = 'hosts' | 'services' | 'routing' | 'audit';

export default function App() {
  const [tab, setTab] = useState<Tab>('hosts');

  const [hosts, setHosts] = useState<string[]>([]);
  const [services, setServices] = useState<string[]>([]);
  const [state, setState] = useState<string>('offline');
  const [hostEndpoint, setHostEndpoint] = useState<string>('');

  const refresh = async () => {
    try {
      const h = await invoke<string[]>('accessmesh_hosts');
      setHosts(h);
      const s = await invoke<string[]>('accessmesh_services');
      setServices(s);
      const snap = await invoke<string>('accessmesh_state_snapshot');
      setState(snap);

      const endpoint = await invoke<string>('accessmesh_get_host_endpoint');
      setHostEndpoint(endpoint);
    } catch (e) {
      setState('error');
    }
  };

  useEffect(() => {
    refresh();
  }, []);

  const autoDetect = async () => {
    try {
      await invoke('accessmesh_auto_detect_endpoint');
      await refresh();
    } catch (e: any) {
      setState(e?.toString?.() ?? 'auto-detect failed');
    }
  };

  const pairNow = async () => {
    try {
      setState('pairing...');
      await invoke('accessmesh_pair');
      await refresh();
    } catch (e: any) {
      setState(e?.toString?.() ?? 'pair failed');
    }
  };

  const header = useMemo(() => {
    return {
      title: 'AccessMesh',
      sub: state
    };
  }, [state]);

  return (
    <div style={{ fontFamily: 'system-ui, -apple-system, Segoe UI, Roboto, sans-serif' }}>
      <header style={{ padding: 16, borderBottom: '1px solid #e5e7eb' }}>
        <div style={{ fontSize: 18, fontWeight: 700 }}>{header.title}</div>
        <div style={{ color: '#6b7280', marginTop: 4 }}>State: {header.sub}</div>
        <nav style={{ display: 'flex', gap: 8, marginTop: 12, flexWrap: 'wrap' }}>
          <button onClick={() => setTab('hosts')}>Pair</button>
          <button onClick={() => setTab('services')}>Services</button>
          <button onClick={() => setTab('routing')}>Routes</button>
          <button onClick={() => setTab('audit')}>Audit</button>
        </nav>
      </header>

      <main style={{ padding: 16 }}>
        {tab === 'hosts' && (
          <HostsScreen hosts={hosts} hostEndpoint={hostEndpoint} onAutoDetect={autoDetect} onPair={pairNow} />
        )}
        {tab === 'services' && <ServicesScreen services={services} />}
        {tab === 'routing' && <RoutingScreen />}
        {tab === 'audit' && <AuditScreen />}
      </main>
    </div>
  );
}
