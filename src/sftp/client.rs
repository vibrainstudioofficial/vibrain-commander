use crate::fs::entry::{classify_file, FileEntry};
use crate::fs::viewer::{format_hex_dump, ViewerContent, MAX_VIEW_BYTES};
use crate::sftp::path::{remote_join, remote_normalize, remote_parent};
use chrono::{DateTime, Local};
use russh::client;
use russh::keys::{load_secret_key, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh_sftp::client::SftpSession;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::runtime::Runtime;

static SFTP_RUNTIME: OnceLock<Arc<Runtime>> = OnceLock::new();

pub fn sftp_runtime() -> Arc<Runtime> {
    SFTP_RUNTIME
        .get_or_init(|| {
            Arc::new(
                tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("Failed to initialize Tokio runtime for SFTP"),
            )
        })
        .clone()
}

#[derive(Debug, Clone)]
pub enum SftpAuth {
    Password(String),
    PrivateKey {
        key_path: PathBuf,
        passphrase: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct SftpConnectParams {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: SftpAuth,
    pub initial_dir: String,
}

struct SshClientHandler;

impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct SftpClient {
    pub host: String,
    pub port: u16,
    pub username: String,
    rt: Arc<Runtime>,
    pub(crate) session: Arc<SftpSession>,
    _ssh_handle: client::Handle<SshClientHandler>,
}

impl std::fmt::Debug for SftpClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SftpClient")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .finish()
    }
}

impl SftpClient {
    pub fn display_endpoint(&self) -> String {
        if self.port == 22 {
            format!("{}@{}", self.username, self.host)
        } else {
            format!("{}@{}:{}", self.username, self.host, self.port)
        }
    }

    pub fn connect(params: SftpConnectParams) -> Result<(Arc<Self>, String), String> {
        let rt = sftp_runtime();
        let host = params.host.trim().to_string();
        let port = params.port;
        let username = params.username.trim().to_string();

        if host.is_empty() {
            return Err("Host cannot be empty.".to_string());
        }
        if username.is_empty() {
            return Err("Username cannot be empty.".to_string());
        }

        let (ssh_handle, sftp_session, start_dir) = rt.block_on(async {
            let config = Arc::new(client::Config {
                inactivity_timeout: Some(Duration::from_secs(120)),
                keepalive_interval: Some(Duration::from_secs(20)),
                keepalive_max: 3,
                ..Default::default()
            });

            let mut ssh = tokio::time::timeout(
                Duration::from_secs(15),
                client::connect(config, (host.as_str(), port), SshClientHandler),
            )
            .await
            .map_err(|_| format!("Connection timed out ({}:{}).", host, port))?
            .map_err(|e| format!("SSH connect failed: {}", e))?;

            let auth_ok = match &params.auth {
                SftpAuth::Password(pw) => ssh
                    .authenticate_password(username.clone(), pw.clone())
                    .await
                    .map_err(|e| format!("Password auth error: {}", e))?
                    .success(),
                SftpAuth::PrivateKey {
                    key_path,
                    passphrase,
                } => {
                    let pass_opt = passphrase
                        .as_deref()
                        .filter(|p| !p.is_empty());
                    let key_pair = load_secret_key(key_path, pass_opt)
                        .map_err(|e| format!("Failed to load SSH key {}: {}", key_path.display(), e))?;
                    let hash_alg = ssh
                        .best_supported_rsa_hash()
                        .await
                        .map_err(|e| format!("RSA hash negotiation failed: {}", e))?
                        .flatten();
                    ssh.authenticate_publickey(
                        username.clone(),
                        PrivateKeyWithHashAlg::new(Arc::new(key_pair), hash_alg),
                    )
                    .await
                    .map_err(|e| format!("Public key auth error: {}", e))?
                    .success()
                }
            };

            if !auth_ok {
                return Err("Authentication rejected by server. Check username / password / SSH key.".to_string());
            }

            let channel = ssh
                .channel_open_session()
                .await
                .map_err(|e| format!("Failed to open SSH channel: {}", e))?;
            channel
                .request_subsystem(true, "sftp")
                .await
                .map_err(|e| format!("Failed to start SFTP subsystem: {}", e))?;

            let sftp = SftpSession::new(channel.into_stream())
                .await
                .map_err(|e| format!("SFTP session init failed: {}", e))?;
            sftp.set_timeout(30);

            let requested = params.initial_dir.trim();
            let resolved = if requested.is_empty() || requested == "." {
                sftp.canonicalize(".")
                    .await
                    .unwrap_or_else(|_| "/".to_string())
            } else {
                sftp.canonicalize(requested)
                    .await
                    .unwrap_or_else(|_| remote_normalize(requested))
            };

            Ok::<_, String>((ssh, sftp, remote_normalize(&resolved)))
        })?;

        let client = Arc::new(Self {
            host,
            port,
            username,
            rt,
            session: Arc::new(sftp_session),
            _ssh_handle: ssh_handle,
        });

        Ok((client, start_dir))
    }

    pub fn read_dir(&self, remote_dir: &str) -> Result<Vec<FileEntry>, String> {
        let dir_norm = remote_normalize(remote_dir);
        let session = Arc::clone(&self.session);

        self.rt.block_on(async move {
            let mut entries = Vec::new();
            if let Some(parent) = remote_parent(&dir_norm) {
                entries.push(FileEntry::parent(PathBuf::from(parent)));
            }

            let read_dir = session
                .read_dir(dir_norm.as_str())
                .await
                .map_err(|e| format!("SFTP read_dir {}: {}", dir_norm, e))?;

            for item in read_dir {
                let name = item.file_name();
                if name == "." || name == ".." {
                    continue;
                }
                let meta = item.metadata();
                let mut is_dir = meta.file_type().is_dir();

                // Follow symlinks to check if they point to a directory
                let full_remote = remote_join(&dir_norm, &name);
                if meta.file_type().is_symlink() {
                    if let Ok(target_meta) = session.metadata(full_remote.as_str()).await {
                        is_dir = target_meta.file_type().is_dir();
                    }
                }

                let size = if is_dir { 0 } else { meta.len() };
                let modified = meta.modified().ok().map(DateTime::<Local>::from);
                let is_hidden = name.starts_with('.');
                let (extension, kind) = classify_file(&name, is_dir, false);

                entries.push(FileEntry {
                    name,
                    path: PathBuf::from(full_remote),
                    is_dir,
                    is_parent: false,
                    is_hidden,
                    is_system: false,
                    size,
                    modified,
                    extension,
                    kind,
                });
            }

            Ok(entries)
        })
    }

    pub fn mkdir_all(&self, base_dir: &str, name: &str) -> Result<String, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Directory name cannot be empty.".to_string());
        }
        let target = remote_join(base_dir, trimmed);
        let session = Arc::clone(&self.session);

        self.rt.block_on(async move {
            let mut acc = String::new();
            for seg in target.trim_start_matches('/').split('/') {
                if seg.is_empty() {
                    continue;
                }
                acc.push('/');
                acc.push_str(seg);
                let exists = session.try_exists(acc.as_str()).await.unwrap_or(false);
                if !exists {
                    session
                        .create_dir(acc.as_str())
                        .await
                        .map_err(|e| format!("SFTP mkdir {}: {}", acc, e))?;
                }
            }
            Ok(target)
        })
    }

    pub fn rename(&self, old_remote: &str, new_remote: &str) -> Result<(), String> {
        let old_norm = remote_normalize(old_remote);
        let new_norm = remote_normalize(new_remote);
        let session = Arc::clone(&self.session);

        self.rt.block_on(async move {
            session
                .rename(old_norm.as_str(), new_norm.as_str())
                .await
                .map_err(|e| format!("SFTP rename failed: {}", e))
        })
    }

    pub fn write_empty_file(&self, remote_path: &str) -> Result<(), String> {
        let norm = remote_normalize(remote_path);
        let session = Arc::clone(&self.session);
        self.rt.block_on(async move {
            session
                .write(norm.as_str(), b"")
                .await
                .map_err(|e| format!("SFTP create file {}: {}", norm, e))
        })
    }

    pub fn read_preview(&self, remote_path: &str) -> Result<ViewerContent, String> {
        let norm = remote_normalize(remote_path);
        let session = Arc::clone(&self.session);

        self.rt.block_on(async move {
            let total_size = session
                .metadata(norm.as_str())
                .await
                .map(|m| m.len())
                .unwrap_or(0);

            let mut file = session
                .open(norm.as_str())
                .await
                .map_err(|e| format!("SFTP open {}: {}", norm, e))?;

            let mut buf = Vec::new();
            let mut chunk = vec![0u8; 64 * 1024];
            let mut truncated = false;

            loop {
                let n = file
                    .read(&mut chunk)
                    .await
                    .map_err(|e| format!("SFTP read {}: {}", norm, e))?;
                if n == 0 {
                    break;
                }
                if buf.len() + n > MAX_VIEW_BYTES {
                    let take = MAX_VIEW_BYTES - buf.len();
                    buf.extend_from_slice(&chunk[..take]);
                    truncated = true;
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            let _ = file.close().await;

            let probe_len = buf.len().min(8192);
            let is_binary = buf[..probe_len].contains(&0u8);
            let text_lines = if is_binary {
                Vec::new()
            } else {
                String::from_utf8_lossy(&buf)
                    .lines()
                    .map(|l| l.to_string())
                    .collect()
            };
            let hex_lines = format_hex_dump(&buf[..buf.len().min(64 * 1024)]);

            Ok(ViewerContent {
                path: PathBuf::from(norm),
                total_size,
                truncated,
                is_binary,
                raw_bytes: buf,
                text_lines,
                hex_lines,
            })
        })
    }

    pub fn disconnect(&self) {
        let session = Arc::clone(&self.session);
        self.rt.block_on(async move {
            let _ = session.close().await;
        });
    }

    pub(crate) fn rt(&self) -> &Arc<Runtime> {
        &self.rt
    }
}
