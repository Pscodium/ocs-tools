//! Variáveis de ambiente persistidas no registro (ocs-env): as do usuário em
//! `HKCU\Environment` e as do sistema em `HKLM\...\Session Manager\Environment`.
//! Lê o registro, e não o ambiente do processo, porque o processo guarda a cópia
//! de quando o app subiu e não separa usuário de sistema.

use std::io;

use super::EnvVar;

type Hkey = isize;
const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as i32 as isize;
const HKEY_LOCAL_MACHINE: Hkey = 0x8000_0002_u32 as i32 as isize;
const KEY_READ: u32 = 0x20019;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const ERROR_SUCCESS: i32 = 0;
const ERROR_NO_MORE_ITEMS: i32 = 259;
const ERROR_MORE_DATA: i32 = 234;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(key: Hkey, sub: *const u16, options: u32, sam: u32, out: *mut Hkey) -> i32;
    fn RegEnumValueW(
        key: Hkey,
        index: u32,
        name: *mut u16,
        name_len: *mut u32,
        reserved: *mut u32,
        kind: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    fn RegCloseKey(key: Hkey) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn ExpandEnvironmentStringsW(src: *const u16, dst: *mut u16, size: u32) -> u32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// `%VAR%` → valor atual (do ambiente deste processo).
pub fn expand(value: &str) -> String {
    let src = wide(value);
    // SAFETY: `src` termina em nul; com size 0 a função só devolve o tamanho.
    let needed = unsafe { ExpandEnvironmentStringsW(src.as_ptr(), std::ptr::null_mut(), 0) };
    if needed == 0 {
        return value.to_string();
    }
    let mut dst = vec![0u16; needed as usize];
    // SAFETY: `dst` tem `needed` posições.
    let n = unsafe { ExpandEnvironmentStringsW(src.as_ptr(), dst.as_mut_ptr(), needed) };
    if n == 0 || n > needed {
        return value.to_string();
    }
    from_wide(&dst)
}

struct Key(Hkey);
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: chave aberta por RegOpenKeyExW.
        unsafe { RegCloseKey(self.0) };
    }
}

pub fn env_vars(system: bool) -> io::Result<Vec<EnvVar>> {
    let (root, path) = if system {
        (
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        )
    } else {
        (HKEY_CURRENT_USER, "Environment")
    };
    let sub = wide(path);
    let mut raw: Hkey = 0;
    // SAFETY: `sub` termina em nul; `raw` recebe a chave aberta.
    let code = unsafe { RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ, &mut raw) };
    if code != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(code));
    }
    let key = Key(raw);

    let mut vars = Vec::new();
    let mut name = vec![0u16; 16_384];
    let mut data = vec![0u8; 8_192];
    let mut index = 0;
    loop {
        let mut name_len = name.len() as u32;
        let mut data_len = data.len() as u32;
        let mut kind = 0u32;
        // SAFETY: buffers com os tamanhos informados.
        let code = unsafe {
            RegEnumValueW(
                key.0,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                std::ptr::null_mut(),
                &mut kind,
                data.as_mut_ptr(),
                &mut data_len,
            )
        };
        match code {
            ERROR_SUCCESS => {}
            ERROR_NO_MORE_ITEMS => break,
            ERROR_MORE_DATA => {
                // Valor maior que o buffer (PATH grande): aumenta e tenta o mesmo índice.
                data.resize((data_len as usize).max(data.len() * 2), 0);
                continue;
            }
            _ => return Err(io::Error::from_raw_os_error(code)),
        }
        index += 1;
        if kind != REG_SZ && kind != REG_EXPAND_SZ {
            continue;
        }
        let units: Vec<u16> = data[..data_len as usize]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        let value = from_wide(&units);
        let expanded = if kind == REG_EXPAND_SZ {
            expand(&value)
        } else {
            value.clone()
        };
        vars.push(EnvVar {
            name: String::from_utf16_lossy(&name[..name_len as usize]),
            value,
            expanded,
        });
    }
    vars.sort_by_key(|v| v.name.to_lowercase());
    Ok(vars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_system_environment() {
        let vars = env_vars(true).unwrap();
        let path = vars.iter().find(|v| v.name.eq_ignore_ascii_case("Path"));
        assert!(path.is_some(), "PATH do sistema existe em qualquer Windows");
        let windir = vars
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case("windir"))
            .unwrap();
        assert!(!windir.expanded.contains('%'), "REG_EXPAND_SZ é expandido");
    }

    #[test]
    fn expands_known_variable() {
        assert!(!expand("%SystemRoot%").contains('%'));
        assert_eq!(expand("sem variável"), "sem variável");
    }
}
