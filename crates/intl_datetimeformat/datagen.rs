use serde_json::{Map, Value};
use std::collections::HashMap;
use std::error::Error;

struct ParsedConn<'a> {
    date_first: bool,
    pre: &'a str,
    mid: &'a str,
    suf: &'a str,
}

impl<'a> ParsedConn<'a> {
    fn parse(conn: &'a str) -> Option<Self> {
        let i1 = conn.find("{1}")?;
        let i0 = conn.find("{0}")?;
        if i1 < i0 {
            Some(Self {
                date_first: true,
                pre: &conn[..i1],
                mid: &conn[i1 + 3..i0],
                suf: &conn[i0 + 3..],
            })
        } else {
            Some(Self {
                date_first: false,
                pre: &conn[..i0],
                mid: &conn[i0 + 3..i1],
                suf: &conn[i1 + 3..],
            })
        }
    }

    fn matches(&self, s: &str, d: &str, t: &str) -> bool {
        let (a, b) = if self.date_first { (d, t) } else { (t, d) };
        if s.len() != self.pre.len() + a.len() + self.mid.len() + b.len() + self.suf.len() {
            return false;
        }
        let Some(rest) = s.strip_prefix(self.pre) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix(a) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix(self.mid) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix(b) else {
            return false;
        };
        rest == self.suf
    }
}

fn collect_conns(cal_obj: &Map<String, Value>) -> Vec<String> {
    let mut conns = Vec::new();
    for field in ["dateTimeFormat", "dateTimeFormatAtTime"] {
        if let Some(Value::Object(m)) = cal_obj.get(field) {
            for k in ["short", "medium", "long", "full"] {
                if let Some(Value::String(v)) = m.get(k)
                    && v.contains("{0}")
                    && v.contains("{1}")
                    && !conns.contains(v)
                {
                    conns.push(v.clone());
                }
            }
        }
    }
    conns
}

fn factor_calendar(cal_obj: &Map<String, Value>, formats: &Map<String, Value>) -> Option<Value> {
    if formats.len() < 200 {
        return None;
    }
    let conns = collect_conns(cal_obj);
    if conns.is_empty() {
        return None;
    }
    let parsed: Vec<ParsedConn<'_>> = conns.iter().filter_map(|c| ParsedConn::parse(c)).collect();
    if parsed.len() != conns.len() {
        return None;
    }

    let items: Vec<(&str, &str)> = formats
        .iter()
        .map(|(k, v)| Some((k.as_str(), v.as_str()?)))
        .collect::<Option<Vec<_>>>()?;

    let mut known_df: HashMap<&str, &str> = HashMap::new();
    if let Some(Value::Object(df)) = cal_obj.get("dateFormat") {
        for v in df.values() {
            if let Some(s) = v.as_str() {
                known_df.insert(s, s);
            }
        }
    }
    let mut known_tf: HashMap<&str, &str> = HashMap::new();
    if let Some(Value::Object(tf)) = cal_obj.get("timeFormat") {
        for v in tf.values() {
            if let Some(s) = v.as_str() {
                known_tf.insert(s, s);
            }
        }
    }

    let mut prefix_map: HashMap<&str, &str> = HashMap::new();
    let mut start = None;
    for (i, &(k, v)) in items.iter().enumerate() {
        let mut found = false;
        for p in &parsed {
            let Some(body) = k.strip_prefix(p.pre).and_then(|s| s.strip_suffix(p.suf)) else {
                continue;
            };
            if p.mid.is_empty() {
                continue;
            }
            let mut search_from = 0usize;
            while let Some(rel) = body[search_from..].find(p.mid) {
                let pos = search_from + rel;
                let a = &body[..pos];
                let b = &body[pos + p.mid.len()..];
                let (d_k, t_k) = if p.date_first { (a, b) } else { (b, a) };
                if (prefix_map.contains_key(d_k) || known_df.contains_key(d_k))
                    && (prefix_map.contains_key(t_k) || known_tf.contains_key(t_k))
                    && items.get(i + 1).is_some_and(|(nk, _)| nk.contains(t_k))
                {
                    found = true;
                    break;
                }
                search_from = pos + body[pos..].chars().next().map_or(1, char::len_utf8);
            }
            if found {
                break;
            }
        }
        if found {
            start = Some(i);
            break;
        }
        prefix_map.insert(k, v);
    }
    let start = start?;
    let suffix = &items[start..];
    if suffix.len() < 2 {
        return None;
    }

    let mut all_d = prefix_map.clone();
    all_d.extend(&known_df);
    let mut all_t = prefix_map;
    all_t.extend(&known_tf);

    fn find_dt<'a>(
        k: &'a str,
        v: &str,
        parsed: &[ParsedConn<'_>],
        all_d: &HashMap<&'a str, &'a str>,
        all_t: &HashMap<&'a str, &'a str>,
    ) -> Vec<(&'a str, &'a str, &'a str, &'a str, usize, usize)> {
        let mut matches = Vec::new();
        for (ci, p) in parsed.iter().enumerate() {
            let Some(body) = k.strip_prefix(p.pre).and_then(|s| s.strip_suffix(p.suf)) else {
                continue;
            };
            if p.mid.is_empty() {
                continue;
            }
            let mut search_from = 0usize;
            while let Some(rel) = body[search_from..].find(p.mid) {
                let pos = search_from + rel;
                let a = &body[..pos];
                let b = &body[pos + p.mid.len()..];
                let (d_k, t_k) = if p.date_first { (a, b) } else { (b, a) };
                if let (Some(&d_v), Some(&t_v)) = (all_d.get(d_k), all_t.get(t_k)) {
                    for (vj, pv) in parsed.iter().enumerate() {
                        if pv.matches(v, d_v, t_v) {
                            matches.push((d_k, d_v, t_k, t_v, ci, vj));
                            break;
                        }
                    }
                }
                search_from = pos + body[pos..].chars().next().map_or(1, char::len_utf8);
            }
        }
        matches
    }

    let m0 = find_dt(suffix[0].0, suffix[0].1, &parsed, &all_d, &all_t);
    let m1 = find_dt(suffix[1].0, suffix[1].1, &parsed, &all_d, &all_t);
    let t0 = m0
        .iter()
        .find(|c| m1.iter().any(|x| x.2 == c.2))
        .map(|c| c.2)?;

    let mut dates: Vec<(&str, &str, usize, usize)> = Vec::new();
    for &(k, v) in suffix {
        let ms = find_dt(k, v, &parsed, &all_d, &all_t);
        let Some(&(d_k, d_v, _, _, ci, vj)) = ms.iter().find(|x| x.2 == t0) else {
            break;
        };
        dates.push((d_k, d_v, ci, vj));
    }
    let n_d = dates.len();
    if n_d == 0 || suffix.len() % n_d != 0 {
        return None;
    }
    let n_t = suffix.len() / n_d;
    let (d0_k, _, d0_ci, d0_vj) = dates[0];
    let mut times: Vec<(&str, &str)> = Vec::with_capacity(n_t);
    for ti in 0..n_t {
        let (k, v) = suffix[ti * n_d];
        let ms = find_dt(k, v, &parsed, &all_d, &all_t);
        let &(_, _, t_k, t_v, _, _) = ms
            .iter()
            .find(|x| x.0 == d0_k && x.4 == d0_ci && x.5 == d0_vj)?;
        times.push((t_k, t_v));
    }

    // Verify 100% exact reconstruction in exact sequence order before accepting.
    let mut idx = 0usize;
    for &(t_k, t_v) in &times {
        for &(d_k, d_v, ci, vj) in &dates {
            let (ek, ev) = suffix[idx];
            if !parsed[ci].matches(ek, d_k, t_k) || !parsed[vj].matches(ev, d_v, t_v) {
                return None;
            }
            idx += 1;
        }
    }

    let mut extra_map = Map::with_capacity(start);
    for &(k, v) in &items[..start] {
        extra_map.insert(k.to_owned(), Value::String(v.to_owned()));
    }
    let mut dates_map = Map::with_capacity(dates.len());
    for &(d_k, d_v, ci, vj) in &dates {
        dates_map.insert(
            d_k.to_owned(),
            Value::Array(vec![
                Value::String(d_v.to_owned()),
                Value::from(ci),
                Value::from(vj),
            ]),
        );
    }
    let mut times_map = Map::with_capacity(times.len());
    for &(t_k, t_v) in &times {
        times_map.insert(t_k.to_owned(), Value::String(t_v.to_owned()));
    }
    let mut out = Map::with_capacity(4);
    out.insert(
        "c".to_owned(),
        Value::Array(conns.into_iter().map(Value::String).collect()),
    );
    out.insert("d".to_owned(), Value::Object(dates_map));
    out.insert("t".to_owned(), Value::Object(times_map));
    out.insert("e".to_owned(), Value::Object(extra_map));
    Some(Value::Object(out))
}

fn transform_locale(json: &mut Value) -> Result<(), Box<dyn Error>> {
    let Some(root) = json.as_object_mut() else {
        return Ok(());
    };
    // Compiled DateTimeFormat delegates number formatting to
    // formatjs_intl_numberformat::registry::Registry::with_compiled_data(),
    // avoiding a duplicate copy of all number/currency locale data in pool.bin.
    root.remove("number");

    let Some(data) = root.get_mut("data").and_then(Value::as_object_mut) else {
        return Ok(());
    };
    let Some(formats_val) = data.remove("formats") else {
        return Ok(());
    };
    let Value::Object(mut formats) = formats_val else {
        data.insert("formats".to_owned(), formats_val);
        return Ok(());
    };

    for (cal, val) in formats.iter_mut() {
        let Some(fmt_map) = val.as_object() else {
            continue;
        };
        let cal_obj = if cal == "gregory" {
            data as &Map<String, Value>
        } else {
            data.get("calendarData")
                .and_then(Value::as_object)
                .and_then(|m| m.get(cal))
                .and_then(Value::as_object)
                .unwrap_or(data)
        };
        if let Some(factored) = factor_calendar(cal_obj, fmt_map) {
            *val = factored;
        }
    }
    data.insert("formats".to_owned(), Value::Object(formats));
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 4 && args[1] == "--compress-blob" {
        let raw = std::fs::read(&args[2])?;
        let compressed = formatjs_intl_data_build::compress_lzma1(&raw);
        let mut out = Vec::with_capacity(8 + compressed.len());
        out.extend_from_slice(b"FJZL");
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&compressed);
        std::fs::write(&args[3], out)?;
        return Ok(());
    }

    use formatjs_intl_datetimeformat::data::LocaleData;

    formatjs_intl_data_build::generate_with_keys_and_transform::<LocaleData>(
        Some(|data| data.calendar_candidates().collect()),
        Some(transform_locale),
    )
}
