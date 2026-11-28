use hidapi::HidApi;
use std::{thread, time::Duration};
use crate::protocol::decode;

#[derive(Debug, Clone)]
pub enum Event { Layer(u8), Status(String), Lost }

pub fn monitor(send: impl Fn(Event)) {
    let mut last_status = String::new();
    loop {
        if let Err(e) = scan_and_read(&send, &mut last_status) {
            status(&send, &mut last_status, format!("HID: {e}"));
        }
        thread::sleep(Duration::from_secs(2));
    }
}
fn status(send: &impl Fn(Event), last: &mut String, text: String) {
    if *last != text { *last = text.clone(); send(Event::Status(text)); }
}
fn scan_and_read(send: &impl Fn(Event), last: &mut String) -> Result<(), String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let targets: Vec<_> = api.device_list().filter(|d| d.vendor_id()==0x3434 && matches!(d.product_id(),0x0440|0xd026)).collect();
    let candidates: Vec<_> = targets.iter().filter(|d| d.usage_page()==0xff60 && d.usage()==0x61).collect();
    if candidates.is_empty() {
        let pages = targets.iter().map(|d| format!("{:04X}/{:04X}",d.usage_page(),d.usage())).collect::<Vec<_>>().join(", ");
        status(send,last,format!("FF60/61 not found ({} target collections: {})",targets.len(),pages));
        return Ok(());
    }
    // Only open the explicitly allowlisted vendor collection. Never write reports.
    let mut devices = Vec::new();
    for d in candidates { if let Ok(dev)=d.open_device(&api) { devices.push(dev); } }
    if devices.is_empty() { return Err("FF60 found but cannot open".into()); }
    status(send,last,format!("FF60 open: {} / waiting for A3",devices.len()));
    let mut buf = [0u8; 128];
    let mut previous: Option<u8> = None;
    let mut reports=0u64; let mut valid=0u64;
    loop {
        for d in &devices {
            match d.read_timeout(&mut buf,100) {
                Ok(0) => {},
                Ok(n) => {
                    reports+=1;
                    if let Some(layer)=decode(&buf[..n]) {
                        valid+=1;
                        if previous!=Some(layer) {previous=Some(layer);send(Event::Layer(layer));}
                    }
                    status(send,last,format!("FF60: {reports} reports / {valid} valid A3"));
                },
                Err(e) => { send(Event::Lost); return Err(e.to_string()); }
            }
        }
    }
}
