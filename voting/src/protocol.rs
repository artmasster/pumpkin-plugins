//! NuVotifier v2. One bounded, non-blocking request per TCP connection.
//! https://github.com/NuVotifier/NuVotifier/wiki/Technical-QA
use super::{Config, Credit, username};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;
use std::{
    collections::VecDeque,
    io::{ErrorKind, Read, Write},
    net::{IpAddr, Ipv4Addr, TcpListener, TcpStream},
    time::{Duration, Instant},
};
const LIMIT: usize = 4096;
const OK: &[u8] = b"{\"status\":\"ok\"}\r\n";
const ERROR: &[u8] = b"{\"status\":\"error\",\"cause\":\"VoteRejected\",\"errorMessage\":\"Vote not accepted\"}\r\n";

#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vote {
    service_name: String,
    username: String,
    address: IpAddr,
    timestamp: u64,
    challenge: String,
    uuid: Option<String>,
}

fn verify(body: &[u8], nonce: &str, now: u64, cfg: &Config) -> Option<Credit> {
    if body.len() > LIMIT {
        return None;
    }
    let envelope: Envelope = serde_json::from_slice(body).ok()?;
    let vote: Vote = serde_json::from_str(&envelope.payload).ok()?;
    let site = cfg
        .sites
        .iter()
        .find(|s| s.enabled && !s.token.is_empty() && s.service.eq_ignore_ascii_case(&vote.service_name))?;
    let sig = STANDARD.decode(&envelope.signature).ok()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(site.token.as_bytes()).ok()?;
    mac.update(envelope.payload.as_bytes());
    mac.verify_slice(&sig).ok()?;
    if nonce.is_empty()
        || vote.challenge != nonce
        || !username(&vote.username)
        || now.abs_diff(vote.timestamp / 1000) > 300
    {
        return None;
    }
    let uuid = match vote.uuid {
        Some(value) => Some(mcsv_common::game::key_of_uuid(&mcsv_common::game::uuid_of_key(&value)?)),
        None => None,
    };
    // The IP must parse but never belongs in the ledger, logs or chat.
    let _ = vote.address;
    let event = format!("net/{}/{}", vote.username.to_ascii_lowercase(), vote.timestamp);
    Some(Credit {
        site: site.id.clone(),
        name: vote.username,
        uuid,
        event,
    })
}
fn length(header: &[u8]) -> Option<usize> {
    if header.len() < 4 || header[..2] != [0x73, 0x3a] {
        return None;
    }
    let size = usize::from(u16::from_be_bytes([header[2], header[3]]));
    (1..=LIMIT).contains(&size).then_some(size + 4)
}
struct Peer {
    stream: TcpStream,
    ip: IpAddr,
    start: Instant,
    nonce: String,
    output: Vec<u8>,
    written: usize,
    done: bool,
    input: Vec<u8>,
}
impl Peer {
    fn new(stream: TcpStream, ip: IpAddr) -> Option<Self> {
        stream.set_nonblocking(true).ok()?;
        let mut bytes = [0u8; 24];
        getrandom::fill(&mut bytes).ok()?;
        let nonce = URL_SAFE_NO_PAD.encode(bytes);
        let output = format!("VOTIFIER 2.0 {nonce}\n").into_bytes();
        Some(Self {
            stream,
            ip,
            start: Instant::now(),
            nonce,
            output,
            written: 0,
            done: false,
            input: Vec::new(),
        })
    }
    fn flush(&mut self) -> bool {
        if self.written < self.output.len() {
            match self.stream.write(&self.output[self.written..]) {
                Ok(0) => return false,
                Ok(n) => self.written += n,
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return true,
                Err(_) => return false,
            }
        }
        self.written < self.output.len() || !self.done
    }
    fn step(&mut self, now: u64, cfg: &Config, credit: &mut impl FnMut(Credit) -> bool) -> bool {
        if self.start.elapsed() > Duration::from_secs(4) || !self.flush() {
            return false;
        }
        if self.done || self.written < self.output.len() {
            return true;
        }
        let mut buf = [0u8; LIMIT + 4];
        match self.stream.read(&mut buf[..LIMIT + 4 - self.input.len()]) {
            Ok(0) => return false,
            Ok(n) => self.input.extend_from_slice(&buf[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return true,
            Err(_) => return false,
        }
        if self.input.len() < 4 {
            return true;
        }
        let ok = if let Some(end) = length(&self.input) {
            if self.input.len() < end {
                return true;
            }
            self.input.len() == end && verify(&self.input[4..end], &self.nonce, now, cfg).is_some_and(credit)
        } else {
            false
        };
        self.output = if ok { OK.to_vec() } else { ERROR.to_vec() };
        self.done = true;
        self.written = 0;
        self.flush()
    }
}
pub(super) struct Receiver {
    listener: TcpListener,
    peers: VecDeque<Peer>,
    pub port: u16,
}
impl Receiver {
    pub fn open(port: u16) -> Result<Option<Self>, String> {
        if port == 0 {
            return Ok(None);
        }
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|_| "Cannot bind voting port")?;
        listener
            .set_nonblocking(true)
            .map_err(|_| "Cannot configure voting socket")?;
        Ok(Some(Self {
            listener,
            peers: VecDeque::new(),
            port,
        }))
    }
    pub fn clear(&mut self) {
        self.peers.clear()
    }
    pub fn poll(&mut self, now: u64, cfg: &Config, mut credit: impl FnMut(Credit) -> bool) {
        let stop = Instant::now() + Duration::from_millis(2);
        for _ in 0..4 {
            let Ok((stream, addr)) = self.listener.accept() else {
                break;
            };
            if self.peers.len() < 24
                && self.peers.iter().filter(|p| p.ip == addr.ip()).count() < 4
                && let Some(peer) = Peer::new(stream, addr.ip())
            {
                self.peers.push_back(peer)
            }
        }
        for _ in 0..self.peers.len().min(8) {
            if Instant::now() >= stop {
                break;
            }
            let Some(mut peer) = self.peers.pop_front() else { break };
            if peer.step(now, cfg, &mut credit) {
                self.peers.push_back(peer)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> Config {
        let mut cfg = Config::default();
        cfg.sites[0].enabled = true;
        cfg.sites[0].token = "unit-test-placeholder".into();
        cfg
    }
    fn body(cfg: &Config) -> Vec<u8> {
        let payload = serde_json::json!({
            "serviceName": "Example", "username": "A_1", "address": "127.0.0.1",
            "timestamp": 500000, "challenge": "abc"
        })
        .to_string();
        let mut mac = Hmac::<Sha256>::new_from_slice(cfg.sites[0].token.as_bytes()).unwrap();
        mac.update(payload.as_bytes());
        let signature = STANDARD.encode(mac.finalize().into_bytes());
        serde_json::to_vec(&serde_json::json!({"payload":payload,"signature":signature})).unwrap()
    }
    #[test]
    fn only_accept_current_authenticated_votes_for_the_configured_site() {
        let mut cfg = config();
        let b = body(&cfg);
        let credit = verify(&b, "abc", 500, &cfg).unwrap();
        assert_eq!(credit.name, "A_1");
        assert_eq!(credit.event, "net/a_1/500000");
        assert!(verify(&b, "different", 500, &cfg).is_none());
        assert!(verify(&b, "abc", 801, &cfg).is_none());
        cfg.sites[0].token.push('a');
        assert!(verify(&b, "abc", 500, &cfg).is_none());
        cfg.sites[0].enabled = false;
        assert!(verify(&b, "abc", 500, &cfg).is_none());
    }
    #[test]
    fn framing_requires_exact_magic_and_a_bounded_size() {
        assert_eq!(length(&[0x73, 0x3a, 1, 0]), Some(260));
        for b in [
            &[0x73, 0x3a, 0][..],
            &[0, 0, 1, 0],
            &[0x73, 0x3a, 0, 0],
            &[0x73, 0x3a, 16, 1],
        ] {
            assert!(length(b).is_none())
        }
    }
}
