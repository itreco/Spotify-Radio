//! Reco's standalone controls and playback policy for Car Radio.
use crate::{log, pad::Skip};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
static GAIN: AtomicU32 = AtomicU32::new(100);
static AUTO_OPEN: AtomicBool = AtomicBool::new(true);
static LAST_OPEN: AtomicU64 = AtomicU64::new(0);
static LAST_TRY: AtomicU64 = AtomicU64::new(0);
static CLOCK: AtomicU32 = AtomicU32::new(0);
static MOVED: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);
static HINTS: AtomicBool = AtomicBool::new(false);
static KEYS: [AtomicU32;5] = [AtomicU32::new(17),AtomicU32::new(37),AtomicU32::new(39),AtomicU32::new(38),AtomicU32::new(40)];

fn time_ms()->u64 {unsafe{windows_sys::Win32::System::SystemInformation::GetTickCount64()}}
fn key_code(value:&str)->Option<u32>{
    let s=value.trim_matches('"').to_ascii_uppercase();
    Some(match s.as_str(){
        "CTRL"=>VK_CONTROL as u32,"ALT"=>18,"SHIFT"=>16,"LEFT"=>VK_LEFT as u32,
        "RIGHT"=>VK_RIGHT as u32,"UP"=>VK_UP as u32,"DOWN"=>VK_DOWN as u32,
        _ if s.len()==1 && s.as_bytes()[0].is_ascii_alphanumeric()=>s.as_bytes()[0] as u32,
        _=>return None
    })
}
fn gain(value:u32){
    GAIN.store(value,Relaxed);
    crate::inject::station_gain(value as f32 / 100.0);
}
pub fn configure(settings:&str){
    let mut volume=100;
    for line in settings.lines(){
        let Some((key,value))=line.split('#').next().unwrap_or("").split_once('=') else{continue};
        let value=value.trim();
        let key=key.trim();
        if key=="volume" {volume=value.parse::<u32>().unwrap_or(100).min(100);}
        if key=="auto_open" {AUTO_OPEN.store(value!="false",Relaxed);}
        if let Some(i)=["modifier","previous","next","louder","quieter"].iter().position(|s|*s==key){
            if let Some(code)=key_code(value){KEYS[i].store(code,Relaxed);}
        }
    }
    gain(volume);
    // GET_GAME_TIMER getter in the supported build. Verify its read-only
    // implementation before using the simulation clock to follow pause.
    let image=crate::image_base();
    if image!=0 {
        let getter=image+0x5f2ef0;
        let supported=unsafe{crate::probe::readable(getter,7) &&
            std::slice::from_raw_parts(getter as *const u8,7)==[0x8b,0x05,0x4a,0xc0,0x5c,0x0a,0xc3] &&
            crate::probe::readable(getter+6+0xa5cc04a,4)};
        READY.store(supported,Relaxed);
        log(if supported {"Car Radio: pause clock verified"} else {"Car Radio: no pause clock; focus detection only"});
    }
}
fn frozen(now:u64,last:u64)->bool{last!=0 && now.saturating_sub(last)>=350}
pub fn allowed()->bool { !PAUSED.load(Relaxed) && crate::pad::game_in_front() }
pub fn listen(tuned:bool)->bool{
    let now=time_ms();
    if READY.load(Relaxed){
        let addr=crate::image_base()+0x5f2ef0+6+0xa5cc04a;
        let value=unsafe{std::ptr::read_volatile(addr as *const u32)};
        if CLOCK.swap(value,Relaxed)!=value || MOVED.load(Relaxed)==0 {MOVED.store(now,Relaxed);}
        PAUSED.store(frozen(now,MOVED.load(Relaxed)),Relaxed);
    }
    let selected=tuned && allowed() && crate::inject::installed();
    ACTIVE.store(selected,Relaxed);
    if selected && !crate::beat::available() && AUTO_OPEN.load(Relaxed){
        let last=LAST_OPEN.load(Relaxed);
        if last==0 || now.saturating_sub(last)>30000 {
            LAST_OPEN.store(now,Relaxed);
            if crate::inject::spotify_pids().is_empty(){launch_spotify();}
        }
    }
    selected && crate::beat::available()
}
fn launch_spotify(){
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWMINNOACTIVE;
    let uri:Vec<u16>="spotify:\0".encode_utf16().collect();
    let result=unsafe{ShellExecuteW(std::ptr::null_mut(),std::ptr::null(),uri.as_ptr(),std::ptr::null(),std::ptr::null(),SW_SHOWMINNOACTIVE)};
    log(if result as usize>32 {"Car Radio: Spotify launch requested"}else{"Car Radio: open Spotify desktop and sign in"});
}
pub fn wake_player(){
    if !allowed() || !ACTIVE.load(Relaxed) {return;}
    let now=time_ms();
    let last=LAST_TRY.load(Relaxed);
    if last!=0 && now.saturating_sub(last)<4000{return;}
    LAST_TRY.store(now,Relaxed);
    if crate::artists::press_play(){log("Car Radio: requested Play on the Spotify transport");}
}
fn adjust(value:u32,dir:i32)->u32{(value as i32 + dir*5).clamp(0,100) as u32}
fn direction(up:bool,down:bool)->i32{up as i32-down as i32}
fn edge(old:u8,new:u8)->Option<Skip>{
    match new & !old {1=>Some(Skip::Previous),2=>Some(Skip::Next),_=>None}
}
fn hint(held:bool,changed:bool){
    if HINTS.swap(held,Relaxed)==held && !changed{return;}
    let clone=crate::setup::CLONE.load(Relaxed);
    if clone==0{return;}
    let text=if held {format!("Spotify  |  {}%  |  Prev / Next   Vol - / +",GAIN.load(Relaxed))}
        else {"Spotify".to_string()};
    unsafe{crate::setup::write_name(clone+crate::setup::NAME_OFF,&text);}
}
#[derive(Default)]
pub struct Keyboard { previous:u8,repeat:Option<Instant>,dir:i32 }
impl Keyboard{
    pub fn poll(&mut self,front:bool)->Option<Skip>{
        let down=|i:usize|unsafe{GetAsyncKeyState(KEYS[i].load(Relaxed) as i32)<0};
        let held=front && ACTIVE.load(Relaxed) && !PAUSED.load(Relaxed) && down(0);
        if !held{self.previous=0;self.repeat=None;self.dir=0;hint(false,false);return None;}
        let mask=(down(1) as u8)|((down(2) as u8)<<1);
        let key=edge(self.previous,mask);self.previous=mask;
        let dir=direction(down(3),down(4));
        let now=Instant::now();
        let change=dir!=0 && (dir!=self.dir||self.repeat.is_none_or(|t|now>=t));
        if change{
            gain(adjust(GAIN.load(Relaxed),dir));
            self.repeat=Some(now+Duration::from_millis(if dir==self.dir{155}else{310}));
        }
        self.dir=dir;hint(true,change);key
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn volume_limits(){assert_eq!(adjust(0,-1),0);assert_eq!(adjust(100,1),100);assert_eq!(adjust(80,-1),75);assert_eq!(direction(true,true),0);}
    #[test] fn no_repeat_skip(){assert_eq!(edge(0,2),Some(Skip::Next));assert_eq!(edge(2,2),None);assert_eq!(edge(0,1),Some(Skip::Previous));}
    #[test] fn frozen_clock(){assert!(!frozen(1349,1000));assert!(frozen(1350,1000));assert!(!frozen(10,0));}
    #[test] fn custom_keys(){assert_eq!(key_code("\"k\""),Some(75));assert_eq!(key_code("left"),Some(37));assert_eq!(key_code(""),None);}
}
