/// POSIX remote path utilities for SFTP (always uses `/` separators).
pub fn remote_normalize(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed == "/" {
        return "/".to_string();
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in trimmed.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", parts.join("/"))
    }
}

pub fn remote_join(base: &str, child: &str) -> String {
    let child_trimmed = child.trim();
    if child_trimmed.starts_with('/') {
        return remote_normalize(child_trimmed);
    }
    let b = remote_normalize(base);
    if b == "/" {
        remote_normalize(&format!("/{}", child_trimmed))
    } else {
        remote_normalize(&format!("{}/{}", b, child_trimmed))
    }
}

pub fn remote_parent(path: &str) -> Option<String> {
    let norm = remote_normalize(path);
    if norm == "/" {
        return None;
    }
    match norm.rfind('/') {
        Some(0) => Some("/".to_string()),
        Some(pos) => Some(norm[..pos].to_string()),
        None => Some("/".to_string()),
    }
}

pub fn remote_file_name(path: &str) -> String {
    let norm = remote_normalize(path);
    if norm == "/" {
        return "/".to_string();
    }
    norm.rsplit('/').next().unwrap_or(&norm).to_string()
}

pub fn remote_breadcrumbs(path: &str) -> Vec<(String, String)> {
    let norm = remote_normalize(path);
    let mut crumbs = vec![("/".to_string(), "/".to_string())];
    if norm == "/" {
        return crumbs;
    }
    let mut acc = String::new();
    for seg in norm.trim_start_matches('/').split('/') {
        if seg.is_empty() {
            continue;
        }
        acc.push('/');
        acc.push_str(seg);
        crumbs.push((seg.to_string(), acc.clone()));
    }
    crumbs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_joins_posix_paths() {
        assert_eq!(remote_normalize(""), "/");
        assert_eq!(remote_normalize("///var//www/./html/"), "/var/www/html");
        assert_eq!(remote_normalize("/var/www/../log"), "/var/log");
        assert_eq!(remote_join("/", "etc"), "/etc");
        assert_eq!(remote_join("/var/www", "index.html"), "/var/www/index.html");
        assert_eq!(remote_join("/var/www", "/etc/hosts"), "/etc/hosts");
        assert_eq!(remote_parent("/var/www"), Some("/var".to_string()));
        assert_eq!(remote_parent("/var"), Some("/".to_string()));
        assert_eq!(remote_parent("/"), None);
        assert_eq!(remote_file_name("/var/www/app.conf"), "app.conf");
    }

    #[test]
    fn builds_remote_breadcrumbs() {
        let b = remote_breadcrumbs("/var/www/html");
        assert_eq!(
            b,
            vec![
                ("/".to_string(), "/".to_string()),
                ("var".to_string(), "/var".to_string()),
                ("www".to_string(), "/var/www".to_string()),
                ("html".to_string(), "/var/www/html".to_string()),
            ]
        );
    }
}
