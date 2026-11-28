#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod protocol;
mod hid;
use serde::{Deserialize, Serialize};
use std::{fs, sync::Mutex, time::Duration, thread};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, menu::{Menu,MenuItem,Submenu}, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{Code,GlobalShortcutExt,Shortcut,ShortcutState};

#[derive(Deserialize, Serialize)]
#[serde(default, rename_all="camelCase")]
struct Config { layer_names: [String;8], display_seconds: f64, enable_function_keys: bool }
impl Default for Config {
    fn default()->Self { Self { layer_names: ["通常操作","ウィンドウ操作","イラスト基本","イラスト補助","イラスト編集","イラスト特殊","予備","統合メニュー"].map(str::to_owned), display_seconds:2.0, enable_function_keys:false } }
}
#[derive(Clone, Serialize)]
struct View { layer: Option<u8>, name:String, source:String }
struct State { cfg:Config, current:View, generation:u64, diagnostic:MenuItem<tauri::Wry>, status:MenuItem<tauri::Wry> }
struct Shared(Mutex<State>);
fn view(layer:Option<u8>,source:&str,cfg:&Config)->View { View {layer,name:layer.map(|i|cfg.layer_names[i as usize].clone()).unwrap_or_else(||"未取得".into()),source:source.into()} }

#[tauri::command]
fn current(app:AppHandle)->View { app.state::<Shared>().0.lock().unwrap().current.clone() }

fn update(app:&AppHandle,layer:Option<u8>,source:&str) {
    {
        let shared=app.state::<Shared>(); let mut s=shared.0.lock().unwrap();
        s.current=view(layer,source,&s.cfg);
        let _=s.status.set_text(format!("{} / {}",s.current.name,s.current.source));
    }
    present(app);
}
fn present(app:&AppHandle) {
    let (v,generation,seconds)={
        let shared=app.state::<Shared>();let mut s=shared.0.lock().unwrap();
        s.generation+=1;(s.current.clone(),s.generation,s.cfg.display_seconds.clamp(0.5,10.0))
    };
    let Some(w)=app.get_webview_window("hud") else {return;};
    if let Ok(p)=app.cursor_position() {
        if let Ok(Some(m))=app.monitor_from_point(p.x,p.y) {
            let pos=m.position(); let size=m.size(); let scale=m.scale_factor();
            if let Ok(outer)=w.outer_size() {
                let margin=(24.0*scale) as i32;
                let _=w.set_position(PhysicalPosition::new(pos.x+size.width as i32-outer.width as i32-margin,pos.y+margin));
            }
        }
    }
    let _=w.emit("layer-state",v); let _=w.show();
    let app=app.clone();
    thread::spawn(move||{
        thread::sleep(Duration::from_secs_f64(seconds));
        let a=app.clone();let _=app.run_on_main_thread(move||{
            if a.state::<Shared>().0.lock().unwrap().generation==generation {
                if let Some(w)=a.get_webview_window("hud") {let _=w.hide();}
            }
        });
    });
}
fn main() {
    // Run a small, hardware-free check of the shipped binary without a GUI.
    if std::env::args().any(|arg| arg == "--self-test") {
        let mut report = [0u8; 32];
        report[..4].copy_from_slice(&[0xa3, 8, 0, 0]);
        std::process::exit(if protocol::decode(&report) == Some(7) { 0 } else { 1 });
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![current])
        .setup(|app|{
            let dir=app.path().app_config_dir()?;fs::create_dir_all(&dir)?;
            let path=dir.join("config.json");
            if !path.exists(){fs::write(&path,serde_json::to_string_pretty(&Config::default())?)?;}
            let (cfg,config_warning)=match fs::read_to_string(&path).ok().and_then(|s|serde_json::from_str::<Config>(&s).ok()) {
                Some(c)=>(c,None),None=>(Config::default(),Some("Invalid config: defaults used")),
            };
            let status=MenuItem::with_id(app,"status","未取得",false,None::<&str>)?;
            let diagnostic=MenuItem::with_id(app,"diag","HID: scanning",false,None::<&str>)?;
            let show=MenuItem::with_id(app,"show","現在の表示",true,None::<&str>)?;
            let reset=MenuItem::with_id(app,"reset","不明に戻す",true,None::<&str>)?;
            let quit=MenuItem::with_id(app,"quit","終了",true,None::<&str>)?;
            let config_info=MenuItem::with_id(app,"config",config_warning.unwrap_or("Config: restart to apply"),false,None::<&str>)?;
            let hotkey_info=MenuItem::with_id(app,"hotkeys","F13–F20: disabled",false,None::<&str>)?;
            let manual=Submenu::with_id(app,"manual","手動同期（表示のみ）",true)?;
            for (i,n) in cfg.layer_names.iter().enumerate(){ manual.append(&MenuItem::with_id(app,format!("layer-{i}"),format!("L{i}  {n}"),true,None::<&str>)?)?; }
            let menu=Menu::with_items(app,&[&status,&diagnostic,&hotkey_info,&config_info,&show,&manual,&reset,&quit])?;
            let initial=view(None,"未取得",&cfg);let hotkeys=cfg.enable_function_keys;
            app.manage(Shared(Mutex::new(State{cfg,current:initial,generation:0,diagnostic,status})));
            let w=app.get_webview_window("hud").ok_or("HUD window missing")?;
            w.set_ignore_cursor_events(true)?;
            let icon=app.default_window_icon().ok_or("Default icon missing")?.clone();
            TrayIconBuilder::with_id("nape").icon(icon).tooltip("Nape Layer HUD").menu(&menu)
                .on_menu_event(|app,e|match e.id().as_ref(){
                    "show"=>present(app),"reset"=>update(app,None,"未取得"),"quit"=>app.exit(0),
                    id=>{if let Some(i)=id.strip_prefix("layer-").and_then(|x|x.parse::<u8>().ok()).filter(|i|*i<8){update(app,Some(i),"手動・未検証");}}
                }).build(app)?;
            if hotkeys {
                let mut count=0;
                for (i,code) in [Code::F13,Code::F14,Code::F15,Code::F16,Code::F17,Code::F18,Code::F19,Code::F20].into_iter().enumerate(){
                    if app.global_shortcut().on_shortcut(Shortcut::new(None,code),move|a,_,event|{
                        if event.state==ShortcutState::Pressed {let a=a.clone();let b=a.clone();let _=a.run_on_main_thread(move||update(&b,Some(i as u8),"Fキー・推定"));}
                    }).is_ok(){count+=1;}
                }
                let _=hotkey_info.set_text(format!("F13–F20: {count}/8 registered"));
            }
            let a=app.handle().clone();
            thread::spawn(move||hid::monitor(|event|{
                let b=a.clone(); let _=a.run_on_main_thread(move||match event{
                    hid::Event::Layer(l)=>update(&b,Some(l),"HID通知"),
                    hid::Event::Status(text)=>{let _=b.state::<Shared>().0.lock().unwrap().diagnostic.set_text(text);},
                    hid::Event::Lost=>{let was_hid=b.state::<Shared>().0.lock().unwrap().current.source=="HID通知";if was_hid{update(&b,None,"切断・未取得");}},
                });
            }));
            Ok(())
        }).run(tauri::generate_context!()).expect("Nape Layer HUD startup failed");
}
