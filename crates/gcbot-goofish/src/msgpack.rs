use base64::Engine;
use serde_json::{Map, Number, Value};

fn convert(v: &rmpv::Value) -> Value {
    match v {
        rmpv::Value::Nil => Value::Null,
        rmpv::Value::Boolean(b) => Value::Bool(*b),
        rmpv::Value::Integer(i) => {
            if let Some(n) = i.as_i64() {
                Value::Number(Number::from(n))
            } else if let Some(u) = i.as_u64() {
                Value::Number(Number::from(u))
            } else {
                Value::Null
            }
        }
        rmpv::Value::F32(f) => Number::from_f64(*f as f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        rmpv::Value::F64(f) => Number::from_f64(*f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        rmpv::Value::String(s) => Value::String(s.as_str().unwrap_or_default().to_string()),
        rmpv::Value::Binary(b) => {
            Value::String(base64::engine::general_purpose::STANDARD.encode(b.as_slice()))
        }
        rmpv::Value::Array(items) => Value::Array(items.iter().map(convert).collect()),
        rmpv::Value::Map(entries) => {
            let mut map = Map::new();
            for (k, val) in entries {
                let key = match k {
                    rmpv::Value::String(s) => s.as_str().unwrap_or_default().to_string(),
                    rmpv::Value::Integer(i) => i
                        .as_i64()
                        .map(|n| n.to_string())
                        .or_else(|| i.as_u64().map(|n| n.to_string()))
                        .unwrap_or_default(),
                    other => format!("{other:?}"),
                };
                map.insert(key, convert(val));
            }
            Value::Object(map)
        }
        rmpv::Value::Ext(_tag, data) => {
            Value::String(base64::engine::general_purpose::STANDARD.encode(data.as_slice()))
        }
    }
}

/// base64 编码的 MessagePack 数据 -> JSON Value
pub fn decrypt_messagepack(data: &str) -> Option<Value> {
    let mut padded = data.to_string();
    let missing = data.len() % 4;
    if missing != 0 {
        padded.push_str(&"=".repeat(4 - missing));
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(padded)
        .ok()?;
    let mut cursor = std::io::Cursor::new(decoded);
    let value = rmpv::decode::read_value(&mut cursor).ok()?;
    Some(convert(&value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_msgpack_map() {
        // map {"1": "hello"} encoded with rmpv then base64
        let val = rmpv::Value::Map(vec![(
            rmpv::Value::String("1".into()),
            rmpv::Value::String("hello".into()),
        )]);
        let mut buf = Vec::new();
        rmpv::encode::write_value(&mut buf, &val).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
        let json = decrypt_messagepack(&b64).unwrap();
        assert_eq!(json.get("1").and_then(|v| v.as_str()), Some("hello"));
    }
}
