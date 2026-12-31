use std::collections::HashMap;

pub fn parse_cookies(cookies: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for part in cookies.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((k, v)) = part.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

pub fn serialize_cookies(map: &HashMap<String, String>) -> String {
    map.iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn get_cookie(cookies: &str, name: &str) -> Option<String> {
    parse_cookies(cookies).remove(name)
}

pub fn get_h5_token(cookies: &str) -> String {
    get_cookie(cookies, "_m_h5_tk")
        .unwrap_or_default()
        .split('_')
        .next()
        .unwrap_or_default()
        .to_string()
}

pub fn get_user_id_from_cookies(cookies: &str) -> Option<String> {
    get_cookie(cookies, "unb").filter(|v| !v.is_empty())
}

/// 将 Set-Cookie 响应头合并到现有 Cookie 字符串。
pub fn merge_set_cookie_headers(existing: &str, headers: &[String]) -> (String, bool) {
    let mut current = parse_cookies(existing);
    let mut changed = false;
    for header in headers {
        let first = header.split(';').next().unwrap_or("").trim();
        if let Some((name, value)) = first.split_once('=') {
            let name = name.trim();
            let value = value.trim();
            if name.is_empty() {
                continue;
            }
            if current.get(name).map(|s| s.as_str()) != Some(value) {
                if value.is_empty() {
                    current.remove(name);
                } else {
                    current.insert(name.to_string(), value.to_string());
                }
                changed = true;
            }
        }
    }
    (serialize_cookies(&current), changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_merge() {
        let cookies = "unb=123; _m_h5_tk=abc_999; cookie2=x";
        assert_eq!(get_user_id_from_cookies(cookies).as_deref(), Some("123"));
        assert_eq!(get_h5_token(cookies), "abc");
        let (merged, changed) =
            merge_set_cookie_headers(cookies, &["_m_h5_tk=def_1; Path=/; HttpOnly".into()]);
        assert!(changed);
        assert_eq!(get_h5_token(&merged), "def");
    }
}
