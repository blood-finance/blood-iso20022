use std::hint::black_box;
use std::time::Instant;

const SAMPLE_PACS008: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
  <FIToFICstmrCdtTrf>
    <GrpHdr>
      <MsgId>NPP-20261230-0001</MsgId>
      <CreDtTm>2026-12-30T03:00:00Z</CreDtTm>
      <NbOfTxs>1</NbOfTxs>
      <SttlmInf><SttlmMtd>CLRG</SttlmMtd></SttlmInf>
    </GrpHdr>
    <CdtTrfTxInf>
      <PmtId>
        <EndToEndId>E2E-INV-9981</EndToEndId>
        <TxId>TX-9981</TxId>
        <UETR>97ed4827-7b6f-4491-a06f-b548d5a7512d</UETR>
      </PmtId>
      <IntrBkSttlmAmt Ccy="AUD">1250.75</IntrBkSttlmAmt>
      <IntrBkSttlmDt>2026-12-30</IntrBkSttlmDt>
      <ChrgBr>SLEV</ChrgBr>
      <Dbtr><Nm>Acme Pty Ltd</Nm></Dbtr>
      <DbtrAcct><Id><Othr><Id>06200012345678</Id></Othr></Id></DbtrAcct>
      <DbtrAgt><FinInstnId><BICFI>CTBAAU2SXXX</BICFI></FinInstnId></DbtrAgt>
      <CdtrAgt><FinInstnId><BICFI>NATAAU3303M</BICFI></FinInstnId></CdtrAgt>
      <Cdtr><Nm>Pacific Roasters</Nm></Cdtr>
      <CdtrAcct><Id><Othr><Id>08200187654321</Id></Othr></Id></CdtrAcct>
      <RmtInf><Ustrd>Invoice 9981</Ustrd></RmtInf>
    </CdtTrfTxInf>
  </FIToFICstmrCdtTrf>
</Document>"#;

struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
}

fn parse_xml_strict(input: &str) -> Result<Node, &'static str> {
    if input.contains("<!DOCTYPE") || input.contains("<!ENTITY") {
        return Err("xxe");
    }
    let b = input.as_bytes();
    let mut pos = 0usize;
    let skip_ws = |p: &mut usize| {
        while *p < b.len() && matches!(b[*p], b' ' | b'\n' | b'\r' | b'\t') {
            *p += 1;
        }
    };
    skip_ws(&mut pos);
    if b[pos..].starts_with(b"<?xml") {
        let end = input[pos..].find("?>").ok_or("bad prolog")?;
        pos += end + 2;
        skip_ws(&mut pos);
    }
    parse_elem(input, b, &mut pos, 0)
}

fn parse_elem(s: &str, b: &[u8], pos: &mut usize, depth: usize) -> Result<Node, &'static str> {
    if depth > 32 || *pos >= b.len() || b[*pos] != b'<' {
        return Err("bad open");
    }
    *pos += 1;
    let name_start = *pos;
    while *pos < b.len() && !matches!(b[*pos], b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/') {
        *pos += 1;
    }
    let name = s[name_start..*pos].to_owned();
    let mut attrs = Vec::new();
    loop {
        while *pos < b.len() && matches!(b[*pos], b' ' | b'\t' | b'\r' | b'\n') {
            *pos += 1;
        }
        if *pos >= b.len() { return Err("eof"); }
        if b[*pos] == b'>' { *pos += 1; break; }
        let ak_start = *pos;
        while *pos < b.len() && b[*pos] != b'=' { *pos += 1; }
        let ak = s[ak_start..*pos].trim().to_owned();
        *pos += 1;
        if b[*pos] != b'"' { return Err("quote"); }
        *pos += 1;
        let av_start = *pos;
        while *pos < b.len() && b[*pos] != b'"' { *pos += 1; }
        let av = s[av_start..*pos].to_owned();
        *pos += 1;
        attrs.push((ak, av));
    }
    let mut children = Vec::new();
    let mut text = String::new();
    loop {
        let t_start = *pos;
        while *pos < b.len() && b[*pos] != b'<' { *pos += 1; }
        let chunk = &s[t_start..*pos];
        if !chunk.trim().is_empty() {
            text.push_str(chunk);
        }
        if *pos + 1 < b.len() && b[*pos + 1] == b'/' {
            *pos += 2;
            let c_start = *pos;
            while *pos < b.len() && b[*pos] != b'>' { *pos += 1; }
            if &s[c_start..*pos] != name { return Err("mismatch"); }
            *pos += 1;
            break;
        }
        children.push(parse_elem(s, b, pos, depth + 1)?);
    }
    Ok(Node { name, attrs, text, children })
}

fn child<'a>(n: &'a Node, name: &str) -> Result<&'a Node, &'static str> {
    n.children.iter().find(|c| c.name == name).ok_or("missing")
}

fn parse_money_minor_2(raw: &str) -> Result<u64, &'static str> {
    let (w, f) = raw.split_once('.').unwrap_or((raw, "00"));
    Ok(w.parse::<u64>().map_err(|_| "amt")? * 100 + f.parse::<u64>().map_err(|_| "amt")?)
}

fn parse_pacs008_amount(xml: &str) -> Result<u64, &'static str> {
    let doc = parse_xml_strict(xml)?;
    let root = child(&doc, "FIToFICstmrCdtTrf")?;
    let grp = child(root, "GrpHdr")?;
    let _msg_id = &child(grp, "MsgId")?.text;
    let tx = child(root, "CdtTrfTxInf")?;
    let pmt = child(tx, "PmtId")?;
    let _e2e = &child(pmt, "EndToEndId")?.text;
    let amt_node = child(tx, "IntrBkSttlmAmt")?;
    let ccy = amt_node.attrs.iter().find(|(k, _)| k == "Ccy").ok_or("ccy")?.1.as_str();
    if ccy != "AUD" { return Err("ccy"); }
    parse_money_minor_2(&amt_node.text)
}

fn main() {
    assert_eq!(parse_pacs008_amount(SAMPLE_PACS008).unwrap(), 125_075);
    for _ in 0..2_000 {
        black_box(parse_pacs008_amount(black_box(SAMPLE_PACS008)).unwrap());
    }
    let samples = 15;
    let iters = 20_000;
    let mut vals = Vec::with_capacity(samples);
    let mut acc = 0u64;
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters {
            acc = acc.wrapping_add(parse_pacs008_amount(black_box(SAMPLE_PACS008)).unwrap());
        }
        vals.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    black_box(acc);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("rust_parse_pacs008: median={:.1} ns/iter", vals[samples / 2]);
}
