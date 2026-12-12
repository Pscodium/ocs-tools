export interface PortEntry {
  protocol: "tcp" | "udp";
  localAddress: string;
  localPort: number;
  remoteAddress: string | null;
  remotePort: number | null;
  state: string | null;
  listening: boolean;
  pid: number | null;
  process: string | null;
}

/** `127.0.0.1:3000` ou `[::1]:3000`. */
export function formatEndpoint(address: string, port: number): string {
  return address.includes(":") ? `[${address}]:${port}` : `${address}:${port}`;
}

/**
 * Número puro casa com porta (prefixo) ou PID (exato); texto casa com processo,
 * endereço ou estado. Vários termos separados por espaço precisam casar todos.
 */
export function filterEntries(entries: PortEntry[], query: string, listeningOnly: boolean): PortEntry[] {
  const terms = query.toLowerCase().split(/\s+/).filter(Boolean);
  return entries.filter((e) => {
    if (listeningOnly && !e.listening) return false;
    return terms.every((term) => {
      if (/^\d+$/.test(term)) {
        return String(e.localPort).startsWith(term) || String(e.pid) === term;
      }
      return [e.process, e.localAddress, e.remoteAddress, e.state, e.protocol]
        .some((field) => field?.toLowerCase().includes(term));
    });
  });
}
