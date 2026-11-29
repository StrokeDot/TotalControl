//! Built-in LAN HTTP server 100% compatible with the owner's existing PC Pulse Android app.
//! - Uses port 8574 and `%LOCALAPPDATA%\PCPulse\pairing-token.txt` so zero re-pairing is needed.
//! - Accepts private IPv4 + loopback only, constant-time 32-hex token check.
//! - Serves an upgraded dark-neon Total Control mobile dashboard at `/` and backward-compatible `/api/stats`.

use crate::core::hardware::HardwareSnapshot;
use crate::core::rgb::ZoneLightingConfig;
use serde_json::json;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const DEFAULT_PORT: u16 = 8574;

#[derive(Debug, Clone)]
pub struct PhoneSharedState {
    pub snapshot: HardwareSnapshot,
    pub active_profile: String,
    pub cooling_mode: String,
    pub motherboard_rgb: ZoneLightingConfig,
    pub ram_rgb: ZoneLightingConfig,
    pub last_phone_seen: Option<Instant>,
    pub last_phone_ip: Option<String>,
}

impl Default for PhoneSharedState {
    fn default() -> Self {
        Self {
            snapshot: HardwareSnapshot::default(),
            active_profile: "RGB Performance".into(),
            cooling_mode: "Balanced (Auto)".into(),
            motherboard_rgb: ZoneLightingConfig::default(),
            ram_rgb: ZoneLightingConfig::default(),
            last_phone_seen: None,
            last_phone_ip: None,
        }
    }
}

pub struct PhoneServer {
    pub token: String,
    pub port: u16,
    running: Arc<AtomicBool>,
    pub shared: Arc<Mutex<PhoneSharedState>>,
    pub last_error: Option<String>,
}

impl PhoneServer {
    pub fn new(port: u16) -> Self {
        let token = load_or_create_pcpulse_token();
        Self {
            token,
            port,
            running: Arc::new(AtomicBool::new(false)),
            shared: Arc::new(Mutex::new(PhoneSharedState::default())),
            last_error: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn pairing_url(&self) -> String {
        let ip = detect_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        format!("http://{}:{}/?token={}", ip, self.port, self.token)
    }

    pub fn is_phone_connected(&self) -> bool {
        self.shared
            .lock()
            .ok()
            .and_then(|s| s.last_phone_seen)
            .is_some_and(|t| t.elapsed() < Duration::from_secs(12))
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }
        let listener = TcpListener::bind(("0.0.0.0", self.port))
            .map_err(|e| format!("Could not bind port {}: {e} (is PC Pulse still running?)", self.port))?;
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("set_nonblocking: {e}"))?;

        self.running.store(true, Ordering::SeqCst);
        self.last_error = None;

        let running = self.running.clone();
        let shared = self.shared.clone();
        let token = self.token.clone();

        thread::Builder::new()
            .name("tc-phone-server".into())
            .spawn(move || {
                while running.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, addr)) => {
                            let st = shared.clone();
                            let tok = token.clone();
                            thread::spawn(move || handle_client(stream, addr, &tok, &st));
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(60));
                        }
                        Err(_) => {
                            thread::sleep(Duration::from_millis(200));
                        }
                    }
                }
            })
            .map_err(|e| format!("spawn server thread: {e}"))?;

        Ok(())
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn update_state(
        &self,
        snapshot: HardwareSnapshot,
        active_profile: String,
        cooling_mode: String,
        motherboard_rgb: ZoneLightingConfig,
        ram_rgb: ZoneLightingConfig,
    ) {
        if let Ok(mut guard) = self.shared.lock() {
            guard.snapshot = snapshot;
            guard.active_profile = active_profile;
            guard.cooling_mode = cooling_mode;
            guard.motherboard_rgb = motherboard_rgb;
            guard.ram_rgb = ram_rgb;
        }
    }
}

impl Drop for PhoneServer {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn token_file_path() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("PCPulse").join("pairing-token.txt");
    }
    PathBuf::from("pairing-token.txt")
}

pub fn is_valid_token_format(token: &str) -> bool {
    token.len() == 32 && token.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn load_or_create_pcpulse_token() -> String {
    let path = token_file_path();
    if let Ok(existing) = fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if is_valid_token_format(trimmed) {
            return trimmed.to_string();
        }
    }
    let mut raw = [0u8; 16];
    let _ = getrandom::getrandom(&mut raw);
    let token = hex::encode(raw);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&path, &token);
    token
}

pub fn is_private_or_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_v4(v4) || v4.is_loopback(),
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                return true;
            }
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_private_v4(v4) || v4.is_loopback();
            }
            false
        }
    }
}

fn is_private_v4(v4: Ipv4Addr) -> bool {
    let [a, b, _, _] = v4.octets();
    a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.as_bytes().iter().zip(b.as_bytes().iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn detect_lan_ip() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("192.168.1.1:80").or_else(|_| sock.connect("8.8.8.8:80")).ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if is_private_v4(v4) => Some(v4.to_string()),
        _ => None,
    }
}

pub fn build_stats_json(state: &PhoneSharedState) -> String {
    let s = &state.snapshot;
    let gpu = s.gpu_name.as_ref().map(|name| {
        json!({
            "name": name,
            "usagePct": s.gpu_usage_pct,
            "vramUsedMb": s.vram_used_mb,
            "vramTotalMb": s.vram_total_mb,
            "tempC": s.gpu_temp_c,
            "powerW": s.gpu_power_w,
            "source": "NVIDIA NVML"
        })
    });
    let fans: Vec<_> = s
        .fans
        .iter()
        .map(|f| {
            json!({
                "id": f.id,
                "name": f.label,
                "rpm": f.rpm,
                "dutyPct": f.current_percent,
                "targetPct": f.target_percent,
            })
        })
        .collect();

    json!({
        "version": "0.1.0",
        "app": "Total Control",
        "timestamp": s.timestamp.to_rfc3339(),
        "computer": s.identity.computer_name,
        "cpu": {
            "usagePct": s.cpu_usage_pct,
            "tempC": s.cpu_temp_c,
            "source": "Windows + PawnIO"
        },
        "memory": {
            "usagePct": s.ram_usage_pct,
            "usedGb": s.ram_used_gb,
            "totalGb": s.ram_total_gb
        },
        "gpu": gpu,
        "network": {
            "downloadMBs": s.net_down_mbs,
            "uploadMBs": s.net_up_mbs
        },
        "cooling": {
            "mode": state.cooling_mode,
            "emergency": s.emergency_cooling,
            "fans": fans
        },
        "profile": state.active_profile,
        "lighting": {
            "motherboard": {
                "enabled": state.motherboard_rgb.enabled,
                "effect": state.motherboard_rgb.effect.label(),
                "brightness": state.motherboard_rgb.brightness
            },
            "ram": {
                "enabled": state.ram_rgb.enabled,
                "effect": state.ram_rgb.effect.label(),
                "brightness": state.ram_rgb.brightness
            }
        },
        "alerts": s.active_alerts
    })
    .to_string()
}

fn handle_client(mut stream: TcpStream, addr: SocketAddr, expected_token: &str, shared: &Arc<Mutex<PhoneSharedState>>) {
    if !is_private_or_loopback(addr.ip()) {
        return;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 || request_line.len() > 2048 {
        return;
    }
    // Drain headers (bounded)
    let mut hdr_bytes = 0usize;
    for _ in 0..40 {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap_or(0);
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        hdr_bytes += n;
        if hdr_bytes > 12_000 {
            return;
        }
    }

    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() != 3 || parts[0] != "GET" || !parts[2].starts_with("HTTP/1.") {
        write_response(&mut stream, 403, "text/plain; charset=utf-8", "Unsupported request.");
        return;
    }

    let (path, query) = parts[1].split_once('?').unwrap_or((parts[1], ""));
    let supplied_token = query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == "token")
        .map(|(_, v)| v);

    match supplied_token {
        Some(tok) if is_valid_token_format(tok) && constant_time_eq(tok, expected_token) => {}
        _ => {
            write_response(&mut stream, 403, "text/plain; charset=utf-8", "Invalid device token.");
            return;
        }
    }

    if let Ok(mut guard) = shared.lock() {
        guard.last_phone_seen = Some(Instant::now());
        guard.last_phone_ip = Some(addr.ip().to_string());
    }

    match path {
        "/" => write_response(&mut stream, 200, "text/html; charset=utf-8", MOBILE_DASHBOARD_HTML),
        "/api/stats" => {
            let body = shared
                .lock()
                .map(|g| build_stats_json(&g))
                .unwrap_or_else(|_| "{}".to_string());
            write_response(&mut stream, 200, "application/json; charset=utf-8", &body);
        }
        _ => write_response(&mut stream, 404, "text/plain; charset=utf-8", "Not found."),
    }
}

fn write_response(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        _ => "Not Found",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

const MOBILE_DASHBOARD_HTML: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="referrer" content="no-referrer"><title>Total Control</title>
<style>
:root{color-scheme:dark;--bg:#090B16;--card:#12162A;--line:#252B4A;--txt:#F1F5FF;--mut:#94A3C8;--cy:#22D3EE;--bl:#3B82F6;--pu:#A855F7;--pk:#EC4899;--ok:#10B981}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(circle at top right,#1d1438,#090B16 55%);color:var(--txt);font-family:system-ui,Segoe UI,sans-serif;min-height:100vh}
main{max-width:980px;margin:auto;padding:18px 14px 32px}.head{display:flex;align-items:center;justify-content:space-between;gap:10px}
.brand{display:flex;align-items:center;gap:10px;font-size:21px;font-weight:800}.badge{width:28px;height:28px;border-radius:8px;background:linear-gradient(135deg,var(--cy),var(--pu));display:grid;place-items:center;font-size:13px;color:#090B16;font-weight:900}
#state{font-size:12px;border:1px solid var(--line);background:#12162Acc;padding:7px 12px;border-radius:999px}
.sub{color:var(--mut);font-size:13px;margin:8px 0 16px}.pillrow{display:flex;flex-wrap:wrap;gap:8px;margin-bottom:14px}
.pill{font-size:12px;padding:6px 11px;border-radius:999px;background:var(--card);border:1px solid var(--line);color:var(--txt)}
#alerts{display:none;margin-bottom:12px;padding:10px 12px;border-radius:12px;border:1px solid #f43f5e88;background:#3b1222;color:#fecdd3;font-size:13px}
.grid{display:grid;grid-template-columns:repeat(2,1fr);gap:12px}@media(min-width:720px){.grid{grid-template-columns:repeat(4,1fr)}}
.card{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:15px}
.lbl{font-size:11px;letter-spacing:1.2px;text-transform:uppercase;color:var(--mut);font-weight:700}
.val{font-size:30px;font-weight:800;margin:8px 0 2px}.det{font-size:12px;color:var(--mut)}
.bar{height:6px;border-radius:99px;background:#1F2544;overflow:hidden;margin-top:10px}.bar i{display:block;height:100%;width:0;transition:width .3s}
.cy i{background:linear-gradient(90deg,var(--cy),var(--bl))}.bl i{background:linear-gradient(90deg,var(--bl),var(--pu))}
.pu i{background:linear-gradient(90deg,var(--pu),var(--pk))}.pk i{background:linear-gradient(90deg,var(--pk),var(--cy))}
h2{font-size:12px;text-transform:uppercase;letter-spacing:1.6px;color:var(--mut);margin:22px 0 10px}
.fans{display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:10px}
.fan{background:var(--card);border:1px solid var(--line);border-radius:13px;padding:12px}.fan strong{display:block;font-size:13px}.fan span{font-size:12px;color:var(--cy)}
</style></head><body><main>
<div class="head"><div class="brand"><span class="badge">TC</span>Total Control</div><span id="state">Connecting…</span></div>
<div class="sub" id="machine">Live telemetry over your home network</div>
<div class="pillrow"><span class="pill" id="prof">Profile: —</span><span class="pill" id="cool">Cooling: —</span><span class="pill" id="rgb">Lighting: —</span></div>
<div id="alerts"></div>
<div class="grid">
  <div class="card cy"><div class="lbl">CPU</div><div class="val"><span id="cpu-t">—</span>°C</div><div class="det">Load <span id="cpu">—</span>%</div><div class="bar"><i id="cpu-b"></i></div></div>
  <div class="card bl"><div class="lbl">GPU</div><div class="val"><span id="gpu-t">—</span>°C</div><div class="det">Load <span id="gpu">—</span>% · <span id="gpu-w">—</span>W</div><div class="bar"><i id="gpu-b"></i></div></div>
  <div class="card pu"><div class="lbl">RAM</div><div class="val"><span id="ram">—</span>%</div><div class="det" id="ram-d">— GB</div><div class="bar"><i id="ram-b"></i></div></div>
  <div class="card pk"><div class="lbl">VRAM</div><div class="val"><span id="vram">—</span>%</div><div class="det" id="vram-d">— GB</div><div class="bar"><i id="vram-b"></i></div></div>
</div>
<h2>Cooling Fans</h2><div class="fans" id="fans"></div>
<h2>Network</h2><div class="card"><div class="det">Download <strong id="down" style="color:var(--cy)">—</strong> MB/s · Upload <strong id="up" style="color:var(--pu)">—</strong> MB/s · <span id="upd"></span></div></div>
</main><script>
'use strict';const $=id=>document.getElementById(id),t=new URLSearchParams(location.search).get('token');
const ok=v=>typeof v==='number'&&Number.isFinite(v),f=v=>ok(v)?String(Math.round(v*10)/10):'—',p=v=>ok(v)?Math.min(100,Math.max(0,v)):0;
async function tick(){
  if(!t){$('state').textContent='Not paired';return}
  try{
    const r=await fetch('/api/stats?token='+encodeURIComponent(t),{cache:'no-store'});
    if(!r.ok)throw Error('rejected');
    const s=await r.json(),g=s.gpu||{},m=s.memory||{},c=s.cpu||{};
    $('state').textContent='● Online';$('state').style.color='#10B981';
    $('machine').textContent=(s.computer||'Windows PC')+' · '+(g.name||'GPU');
    $('prof').textContent='Profile: '+(s.profile||'—');
    $('cool').textContent='Cooling: '+(s.cooling?.mode||'Auto');
    $('rgb').textContent='RGB: '+(s.lighting?.motherboard?.enabled?s.lighting.motherboard.effect:'Off')+' / '+(s.lighting?.ram?.enabled?s.lighting.ram.effect:'Off');
    $('cpu').textContent=f(c.usagePct);$('cpu-t').textContent=ok(c.tempC)?Math.round(c.tempC):'—';$('cpu-b').style.width=p(c.usagePct)+'%';
    $('gpu').textContent=f(g.usagePct);$('gpu-t').textContent=ok(g.tempC)?Math.round(g.tempC):'—';$('gpu-w').textContent=f(g.powerW);$('gpu-b').style.width=p(g.usagePct)+'%';
    $('ram').textContent=f(m.usagePct);$('ram-d').textContent=ok(m.usedGb)?m.usedGb.toFixed(1)+' / '+m.totalGb.toFixed(0)+' GB':'—';$('ram-b').style.width=p(m.usagePct)+'%';
    const vp=ok(g.vramUsedMb)&&ok(g.vramTotalMb)&&g.vramTotalMb>0?(g.vramUsedMb/g.vramTotalMb*100):0;
    $('vram').textContent=f(vp);$('vram-d').textContent=ok(g.vramUsedMb)?(g.vramUsedMb/1024).toFixed(1)+' / '+(g.vramTotalMb/1024).toFixed(0)+' GB':'—';$('vram-b').style.width=p(vp)+'%';
    $('down').textContent=f(s.network?.downloadMBs);$('up').textContent=f(s.network?.uploadMBs);
    const al=s.alerts||[];$('alerts').style.display=al.length?'block':'none';$('alerts').textContent=al.join(' · ');
    const fans=s.cooling?.fans||[];
    $('fans').innerHTML=fans.map(x=>`<div class="fan"><strong>${x.name}</strong><span>${x.rpm} RPM · ${Math.round(x.dutyPct)}%</span></div>`).join('')||'<div class="det">No fans reported yet</div>';
    $('upd').textContent='Updated '+new Date().toLocaleTimeString();
  }catch(e){$('state').textContent='● Offline';$('state').style.color='#f59e0b'}
}
tick();setInterval(tick,1200);
</script></body></html>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn stats_json_is_pcpulse_compatible_and_extended() {
        let mut st = PhoneSharedState::default();
        st.snapshot.cpu_usage_pct = 32.5;
        st.snapshot.cpu_temp_c = Some(47.0);
        st.snapshot.ram_usage_pct = 38.0;
        st.snapshot.ram_used_gb = 12.1;
        st.snapshot.ram_total_gb = 32.0;
        st.snapshot.gpu_name = Some("NVIDIA GeForce RTX 4070 Ti SUPER".into());
        st.snapshot.gpu_usage_pct = Some(41.0);
        st.snapshot.gpu_temp_c = Some(62.0);
        let raw = build_stats_json(&st);
        let v: serde_json::Value = serde_json::from_str(&raw).expect("valid json");
        assert_eq!(v["cpu"]["usagePct"], 32.5);
        assert_eq!(v["cpu"]["tempC"], 47.0);
        assert_eq!(v["memory"]["totalGb"], 32.0);
        assert_eq!(v["gpu"]["tempC"], 62.0);
        assert_eq!(v["profile"], "RGB Performance");
    }

    #[test]
    fn http_server_enforces_token_and_serves_stats() {
        // Bind ephemeral port 0 via manual listener check
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let mut srv = PhoneServer::new(port);
        srv.token = "0123456789abcdef0123456789abcdef".into();
        srv.start().expect("start server");
        thread::sleep(Duration::from_millis(80));

        // 1. Bad token -> 403
        let mut s1 = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        s1.write_all(b"GET /api/stats?token=bad HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut resp1 = String::new();
        s1.read_to_string(&mut resp1).unwrap();
        assert!(resp1.starts_with("HTTP/1.1 403"), "expected 403, got: {resp1}");

        // 2. Valid token -> 200 JSON
        let mut s2 = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        s2.write_all(b"GET /api/stats?token=0123456789abcdef0123456789abcdef HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut resp2 = String::new();
        s2.read_to_string(&mut resp2).unwrap();
        assert!(resp2.starts_with("HTTP/1.1 200"), "expected 200, got: {resp2}");
        assert!(resp2.contains("\"memory\""));
        assert!(srv.is_phone_connected());

        srv.stop();
    }
}
