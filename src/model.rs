use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const MAX_EVENTS: usize = 50_000;
pub const MAX_MS: u64 = 3_600_000;
pub const MAX_FILE: u64 = 8 * 1024 * 1024;
pub const STOP_KEY: u8 = 0x7B;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton { #[default] Left, Right, Middle }
impl MouseButton {
    pub const ALL: [Self; 3] = [Self::Left, Self::Right, Self::Middle];
    pub fn name(self) -> &'static str { match self { Self::Left => "Esquerdo", Self::Right => "Direito", Self::Middle => "Central" } }
    pub fn vk(self) -> u8 { match self { Self::Left => 1, Self::Right => 2, Self::Middle => 4 } }
    pub fn index(self) -> usize { match self { Self::Left => 0, Self::Right => 1, Self::Middle => 2 } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme { Classic, Dark, #[default] Route }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hours: u32, pub minutes: u32, pub seconds: u32, pub millis: u32,
    pub random: bool, pub variation: u32, pub button: MouseButton, pub double: bool,
    pub infinite: bool, pub repeats: u32, pub fixed: bool, pub x: i32, pub y: i32,
    pub click_key: u8, pub record_key: u8, pub play_key: u8,
    #[serde(skip)] pub recorder_open: bool,
    #[serde(skip)] pub hotkeys_paused: bool,
    pub record_move: bool, pub record_click: bool,
    #[serde(skip)] pub record_keys: bool,
    #[serde(skip)] pub allow_keys: bool,
    #[serde(skip)] pub legacy_input: bool,
    pub speed: f32, pub macro_infinite: bool, pub macro_repeats: u32,
    pub macro_pause: u32, pub theme: Theme, pub top: bool,
}
impl Default for Settings {
    fn default() -> Self { Self { hours:0, minutes:0, seconds:0, millis:100, random:false, variation:40,
        button:MouseButton::Left, double:false, infinite:true, repeats:1, fixed:false, x:0, y:0,
        click_key:0x75, record_key:0x76, play_key:0x77, recorder_open:false, hotkeys_paused:false, record_move:true, record_click:true,
        record_keys:false, allow_keys:false, legacy_input:false, speed:1.0, macro_infinite:false, macro_repeats:1, macro_pause:1000,
        theme:Theme::Route, top:false } }
}
impl Settings {
    pub fn interval_ms(&self) -> u64 { ((self.hours as u64 * 3600 + self.minutes as u64 * 60 + self.seconds as u64) * 1000 + self.millis as u64).max(10) }
    pub fn valid(&self) -> Result<(), String> {
        let keys = [self.click_key, self.record_key, self.play_key];
        if keys.iter().any(|k| !(0x70..=0x7A).contains(k)) || keys[0] == keys[1] || keys[0] == keys[2] || keys[1] == keys[2] { return Err("Escolha três atalhos F1–F11 diferentes; F12 é reservado.".into()); }
        if self.hours > 23 || self.minutes > 59 || self.seconds > 59 || self.millis > 999 || self.variation>60_000 { return Err("Intervalo inválido.".into()); }
        if !(1..=1_000_000).contains(&self.repeats) || !(1..=1_000_000).contains(&self.macro_repeats) || !self.speed.is_finite() || !(0.25..=4.0).contains(&self.speed) || self.macro_pause>60_000 { return Err("Repetições ou velocidade inválidas.".into()); }
        Ok(())
    }
    pub fn next_delay(&self, rng: &mut u64) -> Duration {
        let base = self.interval_ms() as i64;
        if !self.random { return Duration::from_millis(base as u64); }
        *rng ^= *rng << 13; *rng ^= *rng >> 7; *rng ^= *rng << 17;
        let span = self.variation as i64;
        let delta = (*rng % (2 * span + 1) as u64) as i64 - span;
        Duration::from_millis((base + delta).max(10) as u64)
    }
}
// Calcula o intervalo relativo sem perder o tempo entre eventos.
pub fn scaled_gap(from:u64,to:u64,speed:f32)->Duration {
    Duration::from_secs_f64(to.saturating_sub(from) as f64 / 1000.0 / speed.clamp(0.25,4.0) as f64)
}
pub fn key_name(k:u8) -> String { format!("F{}", k.saturating_sub(0x70) + 1) }
pub fn allowed_key(k:u8) -> bool {
    matches!(k, 0x08..=0x09 | 0x0D | 0x14 | 0x1B | 0x20..=0x28 | 0x2D..=0x2E | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xA0..=0xA5 | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag="acao", rename_all="snake_case")]
pub enum EventKind { Move { x:i32, y:i32 }, Mouse { button:MouseButton, down:bool }, Key { vk:u8, down:bool } }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event { pub at_ms:u64, pub kind:EventKind }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Macro { pub version:u32, pub duration_ms:u64, pub events:Vec<Event> }
impl Default for Macro { fn default() -> Self { Self {version:1, duration_ms:0, events:vec![]} } }
impl Macro {
    pub fn has_keys(&self)->bool { self.events.iter().any(|e| matches!(e.kind, EventKind::Key {..})) }
    pub fn validate(&self)->Result<(),String> {
        if self.version!=1 || self.duration_ms>MAX_MS || self.events.len()>MAX_EVENTS { return Err("Formato, duração ou quantidade de eventos inválida.".into()); }
        let mut last=0;
        for event in &self.events {
            if event.at_ms<last || event.at_ms>self.duration_ms { return Err("Tempos da macro fora de ordem.".into()); }
            last=event.at_ms;
            match event.kind {
                EventKind::Key {vk,..} if !allowed_key(vk) => return Err("A macro contém uma tecla não permitida.".into()),
                EventKind::Move{x,y} if !(-100_000..=100_000).contains(&x)||!(-100_000..=100_000).contains(&y) => return Err("Coordenadas inválidas.".into()),
                _=>{}
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn macro_gaps(){assert_eq!(scaled_gap(100,200,1.0),Duration::from_millis(100));assert_eq!(scaled_gap(100,200,2.0),Duration::from_millis(50));assert_eq!(scaled_gap(100,100,1.0),Duration::ZERO);}
    #[test] fn legacy_is_opt_in(){let s=Settings{legacy_input:true,..Default::default()};let n:Settings=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(!n.legacy_input);}
    #[test] fn interval() { let s=Settings {hours:1,minutes:2,seconds:3,millis:4,..Default::default()}; assert_eq!(s.interval_ms(),3_723_004); assert_eq!(Settings{millis:0,..Default::default()}.interval_ms(),10); }
    #[test] fn random_limits() { let s=Settings{random:true,..Default::default()}; let mut seed=12345; for _ in 0..1000 {assert!((60..=140).contains(&s.next_delay(&mut seed).as_millis()));} }
    #[test] fn distinct_hotkeys() { assert!(Settings::default().valid().is_ok()); assert!(Settings{click_key:0x76,..Default::default()}.valid().is_err()); }
    #[test] fn reserved_keys() { assert!(!allowed_key(STOP_KEY)); assert!(!allowed_key(0x75)); assert!(allowed_key(0x41)); }
    #[test] fn macro_roundtrip() { let m=Macro{version:1,duration_ms:100,events:vec![Event{at_ms:0,kind:EventKind::Move{x:-100,y:30}}]}; let n:Macro=serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap(); assert_eq!(n.events,m.events); assert!(n.validate().is_ok()); }
    #[test] fn rejects_invalid_macro() { let m=Macro{version:1,duration_ms:10,events:vec![Event{at_ms:11,kind:EventKind::Key{vk:STOP_KEY,down:true}}]}; assert!(m.validate().is_err()); }
    #[test] fn theme_and_privacy(){let s=Settings{theme:Theme::Dark,record_keys:true,allow_keys:true,recorder_open:true,..Default::default()};let n:Settings=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert_eq!(n.theme,Theme::Dark);assert!(!n.record_keys&&!n.allow_keys&&!n.recorder_open);}
}
