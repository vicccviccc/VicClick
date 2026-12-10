use crate::{model::*, win};
use std::{sync::{Arc, Mutex, mpsc}, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Idle, Click, Record, Play, Pick }
impl Mode { pub fn label(self)->&'static str {match self{Self::Idle=>"Parado",Self::Click=>"Clicando",Self::Record=>"Gravando",Self::Play=>"Reproduzindo",Self::Pick=>"Selecionando posição"}} }
#[derive(Clone)]
pub struct Snapshot { pub mode:Mode, pub message:String, pub count:u64, pub elapsed_ms:u64, pub event_count:usize, pub picked:Option<(i32,i32)> }
impl Default for Snapshot {fn default()->Self {Self{mode:Mode::Idle,message:"Pronto".into(),count:0,elapsed_ms:0,event_count:0,picked:None}}}
pub enum Action { Click, Record, Play, Stop, Pick, Replace(Macro), Quit }

pub struct Engine {
    tx:mpsc::Sender<Action>,
    settings:Arc<Mutex<Settings>>, snapshot:Arc<Mutex<Snapshot>>, recording:Arc<Mutex<Macro>>,
    worker:Option<thread::JoinHandle<()>>,
}
impl Engine {
    pub fn new()->Self {
        let (tx,rx)=mpsc::channel();
        let settings=Arc::new(Mutex::new(Settings::default()));
        let snapshot=Arc::new(Mutex::new(Snapshot::default()));
        let recording=Arc::new(Mutex::new(Macro::default()));
        let (s,v,r)=(settings.clone(),snapshot.clone(),recording.clone());
        let worker=thread::spawn(move||Worker::new(s,v,r).run(rx));
        Self{tx,settings,snapshot,recording,worker:Some(worker)}
    }
    pub fn send(&self,a:Action) {let _=self.tx.send(a);}
    pub fn status(&self)->Snapshot {self.snapshot.lock().unwrap().clone()}
    pub fn macro_copy(&self)->Macro {self.recording.lock().unwrap().clone()}
    pub fn macro_meta(&self)->(usize,u64) {let m=self.recording.lock().unwrap();(m.events.len(),m.duration_ms)}
    pub fn update_settings(&self,s:&Settings) {*self.settings.lock().unwrap()=s.clone();}
    pub fn take_pick(&self)->Option<(i32,i32)> {self.snapshot.lock().unwrap().picked.take()}
}
impl Drop for Engine {fn drop(&mut self){self.send(Action::Quit);if let Some(w)=self.worker.take(){let _=w.join();}}}

struct Click { s:Settings, next:Instant, total:u64, second:bool, start:Instant, rng:u64 }
struct Record { s:Settings, ready:Instant, start:Option<Instant>, events:Vec<Event>, pos:Option<(i32,i32)>, keys:[bool;256], buttons:[bool;3] }
struct Playback { s:Settings, data:Macro, start:Instant, next:Instant, index:usize, cycles:u64, held_keys:[bool;256], held_buttons:[bool;3] }
impl Playback {
    fn release(&mut self) {
        for button in MouseButton::ALL {let i=button.index();if self.held_buttons[i]{let _=win::macro_mouse(button,false,self.s.legacy_input);self.held_buttons[i]=false;}}
        for (vk,held) in self.held_keys.iter_mut().enumerate(){if *held {let _=win::macro_key(vk as u8,false,self.s.legacy_input);*held=false;}}
    }
    fn emit(&mut self,kind:&EventKind)->Result<(),String>{
        match *kind {
            EventKind::Move{x,y}=>win::move_to(x,y),
            EventKind::Mouse{button,down}=>{win::macro_mouse(button,down,self.s.legacy_input)?;self.held_buttons[button.index()]=down;Ok(())},
            EventKind::Key{vk,down}=>{win::macro_key(vk,down,self.s.legacy_input)?;self.held_keys[vk as usize]=down;Ok(())},
        }
    }
}
enum Active { Idle, Click(Click), Record(Box<Record>), Play(Box<Playback>), Pick(Instant) }
impl Active {fn mode(&self)->Mode {match self{Self::Idle=>Mode::Idle,Self::Click(_)=>Mode::Click,Self::Record(_)=>Mode::Record,Self::Play(_)=>Mode::Play,Self::Pick(_)=>Mode::Pick}}}
struct Worker {settings:Arc<Mutex<Settings>>,view:Arc<Mutex<Snapshot>>,saved:Arc<Mutex<Macro>>,active:Active,previous:[bool;12]}
impl Worker {
    fn new(settings:Arc<Mutex<Settings>>,view:Arc<Mutex<Snapshot>>,saved:Arc<Mutex<Macro>>)->Self {
        let mut previous=[false;12];for (i,b) in previous.iter_mut().enumerate(){*b=win::down(0x70+i as u8);}
        Self{settings,view,saved,active:Active::Idle,previous}
    }
    fn announce(&self,mode:Mode,msg:impl Into<String>){let mut v=self.view.lock().unwrap();v.mode=mode;v.message=msg.into();}
    fn reset_stats(&self){let mut v=self.view.lock().unwrap();v.count=0;v.elapsed_ms=0;v.event_count=0;}
    fn finish_record(&self,mut r:Record,now:Instant){
        if let Some(start)=r.start {
            let at=now.saturating_duration_since(start).as_millis().min(MAX_MS as u128) as u64;
            for b in MouseButton::ALL {if r.buttons[b.index()] && r.events.len()<MAX_EVENTS {r.events.push(Event{at_ms:at,kind:EventKind::Mouse{button:b,down:false}});}}
            for (vk,held) in r.keys.iter().enumerate(){if *held && allowed_key(vk as u8) && r.events.len()<MAX_EVENTS {r.events.push(Event{at_ms:at,kind:EventKind::Key{vk:vk as u8,down:false}});}}
            let data=Macro{version:1,duration_ms:at,events:r.events};
            if !data.events.is_empty(){let len=data.events.len();*self.saved.lock().unwrap()=data;let mut v=self.view.lock().unwrap();v.event_count=len;v.elapsed_ms=at;}
        }
    }
    fn stop(&mut self,msg:&str){
        match std::mem::replace(&mut self.active,Active::Idle){
            Active::Record(r)=>self.finish_record(*r,Instant::now()),
            Active::Play(mut p)=>p.release(),
            _=>{}
        }
        self.announce(Mode::Idle,msg);
    }
    fn command(&mut self,a:Action)->bool {
        let mode=self.active.mode();
        match a {
            Action::Quit=>{self.stop("Encerrado");return false;},
            Action::Stop=>self.stop("Interrompido"),
            Action::Click if mode==Mode::Click=>self.stop("AutoClicker parado"),
            Action::Record if mode==Mode::Record=>self.stop("Gravação encerrada"),
            Action::Play if mode==Mode::Play=>self.stop("Reprodução encerrada"),
            Action::Replace(data) if mode==Mode::Idle=>{match data.validate(){Ok(())=>{self.view.lock().unwrap().event_count=data.events.len();*self.saved.lock().unwrap()=data;self.announce(Mode::Idle,"Macro carregada");},Err(e)=>self.announce(Mode::Idle,e)}},
            Action::Pick if mode==Mode::Idle=>{self.active=Active::Pick(Instant::now()+Duration::from_secs(3));self.announce(Mode::Pick,"Posicione o cursor. Captura em 3 segundos; F12 cancela.");},
            Action::Click|Action::Record|Action::Play if mode==Mode::Idle=>{
                let s=self.settings.lock().unwrap().clone();
                if let Err(e)=s.valid(){self.announce(Mode::Idle,e);return true;}
                if win::down(STOP_KEY){return true;}self.reset_stats();let now=Instant::now();
                match a {
                    Action::Click=>{let rng=(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64)|1;self.active=Active::Click(Click{s,next:now+Duration::from_secs(1),total:0,second:false,start:now,rng});self.announce(Mode::Click,"Início em 1 segundo. F12 interrompe.");},
                    Action::Record=>{if !s.recorder_open {self.announce(Mode::Idle,"Abra o gravador para iniciar uma gravação.");return true;}if !s.record_move&&!s.record_click&&!s.record_keys{self.announce(Mode::Idle,"Selecione o que gravar.");return true;}
                        self.active=Active::Record(Box::new(Record{s,ready:now+Duration::from_secs(1),start:None,events:vec![],pos:None,keys:[false;256],buttons:[false;3]}));self.announce(Mode::Record,"Gravação começa em 1 segundo. F12 encerra.");},
                    Action::Play=>{if !s.recorder_open {self.announce(Mode::Idle,"Abra o gravador para reproduzir.");return true;}let data=self.saved.lock().unwrap().clone();if data.events.is_empty(){self.announce(Mode::Idle,"Grave ou abra uma macro primeiro.");return true;}if let Err(e)=data.validate(){self.announce(Mode::Idle,e);return true;}
                        if data.has_keys()&&!s.allow_keys{self.announce(Mode::Idle,"Habilite explicitamente a reprodução de teclas.");return true;}
                        let start=now+Duration::from_secs(1);
                        let next=start+scaled_gap(0,data.events[0].at_ms,s.speed);
                        self.active=Active::Play(Box::new(Playback{s,data,start,next,index:0,cycles:0,held_keys:[false;256],held_buttons:[false;3]}));self.announce(Mode::Play,"Reprodução começa em 1 segundo. F12 interrompe.");},
                    _=>{}
                }
            },
            _=>{}
        }
        true
    }
    fn hotkeys(&mut self){
        let mut edges=[false;12];for i in 0..12 {let down=win::down(0x70+i as u8);edges[i]=down&&!self.previous[i];self.previous[i]=down;}
        if win::down(STOP_KEY){if self.active.mode()!=Mode::Idle{self.stop("Parada de emergência (F12)");}return;}
        let s=self.settings.lock().unwrap().clone();
        if s.hotkeys_paused||s.valid().is_err()||win::down(0x11)||win::down(0x12)||win::down(0x10){return;}
        for (key,a) in [(s.click_key,Action::Click),(s.record_key,Action::Record),(s.play_key,Action::Play)]{if edges[(key-0x70) as usize]{self.command(a);break;}}
    }
    fn tick(&mut self){
        let now=Instant::now();let active=std::mem::replace(&mut self.active,Active::Idle);
        self.active=match active {
            Active::Idle=>Active::Idle,
            Active::Pick(deadline)=>if now>=deadline {if let Some(p)=win::cursor(){self.view.lock().unwrap().picked=Some(p);self.announce(Mode::Idle,"Posição capturada");}else{self.announce(Mode::Idle,"Não foi possível obter o cursor");}Active::Idle}else{Active::Pick(deadline)},
            Active::Click(mut c)=>{
                if now<c.next{Active::Click(c)}else{
                    let result=if c.s.fixed {win::move_to(c.s.x,c.s.y).and_then(|_|win::click(c.s.button))}else{win::click(c.s.button)};
                    if let Err(e)=result{self.announce(Mode::Idle,e);Active::Idle}else{
                        if c.s.double&&!c.second{c.second=true;c.next=now+Duration::from_millis(45);self.announce(Mode::Click,"AutoClicker ativo");Active::Click(c)}else{
                            c.second=false;c.total+=1;{let mut v=self.view.lock().unwrap();v.count=c.total;v.elapsed_ms=now.duration_since(c.start).as_millis() as u64;v.message="AutoClicker ativo".into();}
                            if !c.s.infinite&&c.total>=c.s.repeats as u64{self.announce(Mode::Idle,"Repetições concluídas");Active::Idle}else{c.next=now+c.s.next_delay(&mut c.rng);Active::Click(c)}
                        }
                    }
                }
            },
            Active::Record(mut r)=>{
                if now<r.ready{Active::Record(r)}else{
                    if r.start.is_none(){r.start=Some(now);r.pos=win::cursor();if let Some((x,y))=r.pos{if r.s.record_move||r.s.record_click{r.events.push(Event{at_ms:0,kind:EventKind::Move{x,y}});}}self.announce(Mode::Record,"GRAVANDO — F12 para encerrar");}
                    let at=now.saturating_duration_since(r.start.unwrap()).as_millis().min(MAX_MS as u128) as u64;
                    if r.s.record_move {if let Some(p)=win::cursor(){if Some(p)!=r.pos {r.pos=Some(p);r.events.push(Event{at_ms:at,kind:EventKind::Move{x:p.0,y:p.1}});}}}
                    if r.s.record_click {for b in MouseButton::ALL {let i=b.index();let pressed=win::down(b.vk());if pressed!=r.buttons[i]{if !r.s.record_move {if let Some((x,y))=win::cursor(){r.events.push(Event{at_ms:at,kind:EventKind::Move{x,y}});}}r.buttons[i]=pressed;r.events.push(Event{at_ms:at,kind:EventKind::Mouse{button:b,down:pressed}});}}}
                    if r.s.record_keys {for vk in 0u8..=255 {if allowed_key(vk){let pressed=win::down(vk);if pressed!=r.keys[vk as usize]{r.keys[vk as usize]=pressed;r.events.push(Event{at_ms:at,kind:EventKind::Key{vk,down:pressed}});}}}}
                    {let mut v=self.view.lock().unwrap();v.elapsed_ms=at;v.event_count=r.events.len();}
                    if at>=MAX_MS||r.events.len()>=MAX_EVENTS-512{self.finish_record(*r,now);self.announce(Mode::Idle,"Limite de gravação atingido");Active::Idle}else{Active::Record(r)}
                }
            },
            Active::Play(mut p)=>{
                if now<p.start{Active::Play(p)}else{
                    let at=(now.duration_since(p.start).as_secs_f64()*1000.0*p.s.speed as f64) as u64;
                    let mut err=None;let mut batch=0;
                    // Preserve os intervalos reais, mesmo se o agendador atrasar.
                    // Eventos simultâneos continuam juntos, mas não comprimimos um intervalo gravado.
                    while p.index<p.data.events.len()&&Instant::now()>=p.next&&batch<64 {
                        if win::down(STOP_KEY){err=Some("Parada de emergência (F12)".into());break;}
                        let event=p.data.events[p.index];
                        if let Err(e)=p.emit(&event.kind){err=Some(e);break;}
                        p.index+=1;batch+=1;
                        let following=p.data.events.get(p.index).map(|e|e.at_ms).unwrap_or(p.data.duration_ms);
                        p.next=Instant::now()+scaled_gap(event.at_ms,following,p.s.speed);
                    }
                    if let Some(e)=err{p.release();self.announce(Mode::Idle,e);Active::Idle}else{
                        {let mut v=self.view.lock().unwrap();v.count=p.cycles;v.event_count=p.index;v.elapsed_ms=at.min(p.data.duration_ms);v.message="Reproduzindo — F12 interrompe".into();}
                        if p.index==p.data.events.len()&&Instant::now()>=p.next{p.release();p.cycles+=1;self.view.lock().unwrap().count=p.cycles;
                            if !p.s.macro_infinite&&p.cycles>=p.s.macro_repeats as u64{self.announce(Mode::Idle,"Reprodução concluída");Active::Idle}else{p.index=0;p.start=Instant::now()+Duration::from_millis((p.s.macro_pause as u64).max(10));p.next=p.start+scaled_gap(0,p.data.events[0].at_ms,p.s.speed);Active::Play(p)}
                        }else{Active::Play(p)}
                    }
                }
            }
        }
    }
    fn run(mut self,rx:mpsc::Receiver<Action>){
        loop {
            let timeout=match &self.active {
                Active::Play(p)=>p.next.saturating_duration_since(Instant::now()).min(Duration::from_millis(5)),
                Active::Idle=>Duration::from_millis(10),
                _=>Duration::from_millis(5),
            };
            match rx.recv_timeout(timeout){Ok(a)=>{if !self.command(a){break;}},Err(mpsc::RecvTimeoutError::Timeout)=>{},Err(mpsc::RecvTimeoutError::Disconnected)=>{self.stop("Encerrado");break;}}self.hotkeys();self.tick();}
    }
}
