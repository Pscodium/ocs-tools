//! ocs-ports: portas TCP/UDP em uso, com processo, e encerrar processo.
//! Lido só quando a janela pede (abrir, atualizar, depois de encerrar); nada em background.

use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState};
use serde::Serialize;
use tauri::WebviewWindow;

use crate::{
    api,
    platform::{self, KillError},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortEntry {
    pub protocol: &'static str,
    pub local_address: String,
    pub local_port: u16,
    pub remote_address: Option<String>,
    pub remote_port: Option<u16>,
    /// Estado TCP (`LISTEN`, `ESTABLISHED`…). `None` para UDP.
    pub state: Option<String>,
    /// TCP em LISTEN ou qualquer UDP: é o que "está usando a porta".
    pub listening: bool,
    pub pid: Option<u32>,
    pub process: Option<String>,
}

pub fn list() -> Result<Vec<PortEntry>, String> {
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )
    .map_err(|e| format!("não foi possível ler as portas: {e}"))?;
    let names = platform::process_names();

    let mut entries: Vec<PortEntry> = sockets
        .into_iter()
        .map(|socket| {
            let pid = socket.associated_pids.first().copied();
            let process = pid.and_then(|p| names.get(&p).cloned());
            match socket.protocol_socket_info {
                ProtocolSocketInfo::Tcp(tcp) => {
                    let listening = tcp.state == TcpState::Listen;
                    PortEntry {
                        protocol: "tcp",
                        local_address: tcp.local_addr.to_string(),
                        local_port: tcp.local_port,
                        remote_address: (!listening).then(|| tcp.remote_addr.to_string()),
                        remote_port: (!listening).then_some(tcp.remote_port),
                        state: Some(tcp_state_label(&tcp.state).into()),
                        listening,
                        pid,
                        process,
                    }
                }
                ProtocolSocketInfo::Udp(udp) => PortEntry {
                    protocol: "udp",
                    local_address: udp.local_addr.to_string(),
                    local_port: udp.local_port,
                    remote_address: None,
                    remote_port: None,
                    state: None,
                    listening: true,
                    pid,
                    process,
                },
            }
        })
        .collect();

    // O SO pode devolver o mesmo socket mais de uma vez (ex.: dual-stack, TIME_WAIT
    // sem PID). Ordena pela tupla inteira e remove repetidos exatos.
    entries.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    entries.dedup();
    Ok(entries)
}

#[allow(clippy::type_complexity)]
fn sort_key(
    e: &PortEntry,
) -> (
    u16,
    &str,
    Option<u32>,
    &str,
    Option<&str>,
    Option<u16>,
    Option<&str>,
) {
    (
        e.local_port,
        e.protocol,
        e.pid,
        &e.local_address,
        e.remote_address.as_deref(),
        e.remote_port,
        e.state.as_deref(),
    )
}

fn tcp_state_label(state: &TcpState) -> &'static str {
    match state {
        TcpState::Closed => "CLOSED",
        TcpState::Listen => "LISTEN",
        TcpState::SynSent => "SYN_SENT",
        TcpState::SynReceived => "SYN_RECEIVED",
        TcpState::Established => "ESTABLISHED",
        TcpState::FinWait1 => "FIN_WAIT_1",
        TcpState::FinWait2 => "FIN_WAIT_2",
        TcpState::CloseWait => "CLOSE_WAIT",
        TcpState::Closing => "CLOSING",
        TcpState::LastAck => "LAST_ACK",
        TcpState::TimeWait => "TIME_WAIT",
        TcpState::DeleteTcb => "DELETE_TCB",
        _ => "UNKNOWN",
    }
}

/// PIDs que nunca devem ser encerrados por aqui.
fn validate_kill(pid: u32, own_pid: u32) -> Result<(), String> {
    match pid {
        0 | 4 => Err(format!(
            "O PID {pid} é do sistema e não pode ser encerrado."
        )),
        p if p == own_pid => Err("Esse é o próprio OCS Tools.".into()),
        _ => Ok(()),
    }
}

fn kill_message(pid: u32, name: Option<&str>, err: KillError) -> String {
    let who = match name {
        Some(n) => format!("{n} (PID {pid})"),
        None => format!("PID {pid}"),
    };
    match err {
        KillError::AccessDenied => format!(
            "Sem permissão para encerrar {who}: ele pertence a outro usuário ou ao sistema. \
             Para isso, rode o OCS Tools como administrador."
        ),
        KillError::NotFound => format!("{who} já tinha terminado."),
        KillError::Other(e) => format!("Não foi possível encerrar {who}: {e}"),
    }
}

// `async`: roda fora da thread principal (o kill pode esperar até 2 s o processo sair).
#[tauri::command]
pub async fn ports_list(window: WebviewWindow) -> Result<Vec<PortEntry>, String> {
    api::require(&window, "process:list")?;
    list()
}

#[tauri::command]
pub async fn ports_kill(window: WebviewWindow, pid: u32) -> Result<(), String> {
    api::require(&window, "process:kill")?;
    validate_kill(pid, std::process::id())?;
    platform::kill_process(pid).map_err(|err| {
        let names = platform::process_names();
        kill_message(pid, names.get(&pid).map(String::as_str), err)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{TcpListener, UdpSocket};

    #[test]
    fn lists_our_own_tcp_listener_and_udp_socket_with_process() {
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let (tcp_port, udp_port) = (
            tcp.local_addr().unwrap().port(),
            udp.local_addr().unwrap().port(),
        );
        let me = std::process::id();

        let entries = list().unwrap();
        let find = |proto: &str, port: u16| {
            entries
                .iter()
                .find(|e| e.protocol == proto && e.local_port == port)
                .unwrap_or_else(|| panic!("{proto}:{port} não listado"))
        };

        let t = find("tcp", tcp_port);
        assert!(t.listening);
        assert_eq!(t.state.as_deref(), Some("LISTEN"));
        assert_eq!(t.pid, Some(me));
        assert!(t.process.is_some());
        assert_eq!(t.remote_address, None);

        let u = find("udp", udp_port);
        assert!(u.listening);
        assert_eq!(u.pid, Some(me));
    }

    #[test]
    fn entries_sorted_by_port() {
        let entries = list().unwrap();
        assert!(entries
            .windows(2)
            .all(|w| w[0].local_port <= w[1].local_port));
    }

    #[test]
    fn refuses_system_and_own_pid() {
        assert!(validate_kill(0, 100).is_err());
        assert!(validate_kill(4, 100).is_err());
        assert!(validate_kill(100, 100).is_err());
        assert!(validate_kill(1234, 100).is_ok());
    }

    #[test]
    fn access_denied_message_explains_without_elevating() {
        let msg = kill_message(888, Some("svchost.exe"), KillError::AccessDenied);
        assert!(msg.contains("svchost.exe (PID 888)"));
        assert!(msg.contains("administrador"));
    }
}
