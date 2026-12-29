#!/usr/bin/env python3
"""Idiomatic Python stdlib (C-backed expat ElementTree) baseline matching blood_iso20022.bench_parse_pacs008."""

import statistics
import time
import xml.etree.ElementTree as ET

SAMPLE_PACS008 = """<?xml version="1.0" encoding="UTF-8"?>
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
</Document>"""

NS = "{urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08}"


def parse_pacs008_amount(xml_text: str) -> int:
    assert "<!DOCTYPE" not in xml_text and "<!ENTITY" not in xml_text
    doc = ET.fromstring(xml_text)
    root = doc.find(f"{NS}FIToFICstmrCdtTrf")
    tx = root.find(f"{NS}CdtTrfTxInf")
    amt = tx.find(f"{NS}IntrBkSttlmAmt")
    assert amt.attrib["Ccy"] == "AUD"
    w, f = amt.text.split(".")
    return int(w) * 100 + int(f)


if __name__ == "__main__":
    assert parse_pacs008_amount(SAMPLE_PACS008) == 125_075
    for _ in range(500):
        parse_pacs008_amount(SAMPLE_PACS008)
    vals = []
    iters = 2_000
    for _ in range(15):
        t0 = time.perf_counter_ns()
        for _ in range(iters):
            parse_pacs008_amount(SAMPLE_PACS008)
        vals.append((time.perf_counter_ns() - t0) / iters)
    print(f"python_parse_pacs008: median={statistics.median(vals):.1f} ns/iter")
