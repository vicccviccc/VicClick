use crate::{engine::{Action,Engine,Mode,Snapshot},model::*,theme};
use eframe::egui::{self, Color32, RichText, Vec2, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId, WindowLevel};
use std::{fs, io::Read, time::Duration};

pub struct VicClick {
    engine:Engine, settings:Settings, recorder:bool, compact:bool, shortcuts:bool,
    pending_keys:[u8;3], notice:String, last_mode:Mode,
}
impl VicClick {
    pub fn new(cc:&eframe::CreationContext<'_>)->Self {
        let settings=load_settings();
        let engine=Engine::new();
        engine.update_settings(&settings);
        theme::apply(&cc.egui_ctx,settings.theme);
        cc.egui_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if settings.top{WindowLevel::AlwaysOnTop}else{WindowLevel::Normal}));
        Self{engine,settings,recorder:false,compact:false,shortcuts:false,pending_keys:[0x75,0x76,0x77],notice:String::new(),last_mode:Mode::Idle}
    }
    fn action(&self,a:Action){self.engine.update_settings(&self.settings);self.engine.send(a);}
    fn accent(&self)->Color32{match self.settings.theme{Theme::Route=>Color32::from_rgb(39,105,63),Theme::Dark=>Color32::from_rgb(193,171,255),Theme::Classic=>Color32::from_rgb(38,83,154)}}
    fn status_line(&self,ui:&mut egui::Ui,s:&Snapshot){
        let color=match s.mode {Mode::Idle=>ui.visuals().weak_text_color(),Mode::Record=>Color32::from_rgb(200,58,64),_=>self.accent()};
        ui.horizontal_wrapped(|ui|{ui.label(RichText::new("●").color(color));ui.label(RichText::new(s.mode.label()).strong().color(color));ui.label(&s.message);});
    }
    fn main_panel(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        let idle=s.mode==Mode::Idle;
        ui.horizontal(|ui|{
            ui.heading(RichText::new("VicClick").size(25.0).strong().color(self.accent()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(RichText::new(concat!("v", env!("CARGO_PKG_VERSION"))).weak());});
        });
        self.status_line(ui,s);
        if self.settings.theme==Theme::Route{theme::route(ui,!idle);}
        ui.separator();
        // Os botões de parada ficam fora da área rolável.
        egui::TopBottomPanel::bottom("unused").show_inside(ui,|ui|{
            ui.columns(2,|cols|{
                let w=cols[0].available_width();
                let fill=if self.settings.theme==Theme::Route{Color32::from_rgb(161,208,126)}else{Color32::from_rgb(193,171,255)};
                let start=egui::Button::new(RichText::new(format!("Iniciar ({})",key_name(self.settings.click_key))).strong().color(Color32::from_rgb(25,35,24))).fill(fill).min_size(Vec2::new(w,34.0));
                if cols[0].add_enabled(idle,start).clicked(){self.action(Action::Click);}
                let w=cols[1].available_width();
                if cols[1].add_enabled(!idle,egui::Button::new("Parar (F12)").min_size(Vec2::new(w,34.0))).clicked(){self.action(Action::Stop);}
                let w=cols[0].available_width();
                if cols[0].add_enabled(idle,egui::Button::new("Atalhos").min_size(Vec2::new(w,28.0))).clicked(){self.pending_keys=[self.settings.click_key,self.settings.record_key,self.settings.play_key];self.shortcuts=true;}
                let w=cols[1].available_width();
                if cols[1].add(egui::Button::new("Gravar / Reproduzir").min_size(Vec2::new(w,28.0))).clicked(){self.recorder=true;self.settings.recorder_open=true;}
            });
            ui.horizontal_wrapped(|ui|{ui.small(format!("Repetições concluídas: {}",s.count));ui.separator();ui.small("F12: parada de emergência");});
            if !self.notice.is_empty(){ui.label(RichText::new(&self.notice).color(self.accent()));}
        });
        egui::ScrollArea::vertical().auto_shrink([false,true]).show(ui,|ui|{
            ui.add_enabled_ui(idle,|ui|{
                ui.group(|ui|{
                    ui.set_width(ui.available_width());ui.label(RichText::new("Intervalo entre cliques").strong());
                    ui.horizontal_wrapped(|ui|{
                        number(ui,&mut self.settings.hours,0..=23,"h");
                        number(ui,&mut self.settings.minutes,0..=59,"min");
                        number(ui,&mut self.settings.seconds,0..=59,"s");
                        number(ui,&mut self.settings.millis,0..=999,"ms");
                    });
                    ui.horizontal_wrapped(|ui|{ui.checkbox(&mut self.settings.random,"Variação aleatória ±");ui.add_enabled(self.settings.random,egui::DragValue::new(&mut self.settings.variation).range(0..=60000).suffix(" ms"));});
                    ui.small(format!("Intervalo base: {} ms (mínimo de 10 ms)",self.settings.interval_ms()));
                });
                ui.columns(2,|columns|{
                    columns[0].group(|ui|{
                        ui.set_width(ui.available_width());ui.label(RichText::new("Opções de clique").strong());
                        ui.label("Botão do mouse");
                        egui::ComboBox::from_id_salt("mouse_button").selected_text(self.settings.button.name()).show_ui(ui,|ui|{for b in MouseButton::ALL {ui.selectable_value(&mut self.settings.button,b,b.name());}});
                        ui.label("Tipo de clique");
                        egui::ComboBox::from_id_salt("click_type").selected_text(if self.settings.double{"Duplo"}else{"Simples"}).show_ui(ui,|ui|{ui.selectable_value(&mut self.settings.double,false,"Simples");ui.selectable_value(&mut self.settings.double,true,"Duplo");});
                    });
                    columns[1].group(|ui|{
                        ui.set_width(ui.available_width());ui.label(RichText::new("Repetições").strong());
                        ui.radio_value(&mut self.settings.infinite,false,"Quantidade");
                        ui.add_enabled(!self.settings.infinite,egui::DragValue::new(&mut self.settings.repeats).range(1..=1_000_000).suffix(" vezes"));
                        ui.radio_value(&mut self.settings.infinite,true,"Até interromper");
                    });
                });
                ui.group(|ui|{
                    ui.set_width(ui.available_width());ui.label(RichText::new("Posição do cursor").strong());
                    ui.radio_value(&mut self.settings.fixed,false,"Posição atual");
                    ui.horizontal_wrapped(|ui|{
                        ui.radio_value(&mut self.settings.fixed,true,"Posição fixa");
                        if ui.button("Selecionar (3s)").clicked(){self.action(Action::Pick);}
                    });
                    ui.horizontal(|ui|{
                        ui.add_enabled(self.settings.fixed,egui::DragValue::new(&mut self.settings.x).range(-100000..=100000).prefix("X: "));
                        ui.add_enabled(self.settings.fixed,egui::DragValue::new(&mut self.settings.y).range(-100000..=100000).prefix("Y: "));
                    });
                });
            });
        });
    }
    fn recorder_panel(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        let idle=s.mode==Mode::Idle;
        let (event_count,duration_ms)=self.engine.macro_meta();
        ui.horizontal(|ui|{ui.heading(RichText::new("Recorder").color(self.accent()));ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.checkbox(&mut self.compact,"Compacto");});});
        self.status_line(ui,s);
        ui.horizontal_wrapped(|ui|{
            let playing=s.mode==Mode::Play;let recording=s.mode==Mode::Record;
            if ui.add_enabled(idle||playing,egui::Button::new(if playing {"■ Parar"}else{"▶ Reproduzir"}).min_size(Vec2::new(105.0,34.0))).clicked(){self.action(Action::Play);}
            if ui.add_enabled(idle||recording,egui::Button::new(RichText::new(if recording{"■ Encerrar"}else{"● Gravar"}).color(Color32::from_rgb(200,58,64))).min_size(Vec2::new(100.0,34.0))).clicked(){self.action(Action::Record);}
            if ui.add_enabled(!idle,egui::Button::new("Parar tudo").min_size(Vec2::new(85.0,34.0))).clicked(){self.action(Action::Stop);}
        });
        ui.horizontal_wrapped(|ui|{ui.small(format!("{} eventos",if s.mode==Mode::Record{s.event_count}else{event_count}));ui.separator();ui.small(format!("Tempo: {:.1} s",(if idle{duration_ms}else{s.elapsed_ms}) as f64/1000.0));});
        ui.small(format!("{} gravar · {} reproduzir · F12 parar",key_name(self.settings.record_key),key_name(self.settings.play_key)));
        if self.compact{return;}
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false,true]).show(ui,|ui|{
            ui.add_enabled_ui(idle,|ui|{
                ui.group(|ui|{
                    ui.set_width(ui.available_width());ui.label(RichText::new("Gravação").strong());
                    ui.checkbox(&mut self.settings.record_move,"Movimentos do mouse");
                    ui.checkbox(&mut self.settings.record_click,"Cliques do mouse");
                    ui.checkbox(&mut self.settings.record_keys,"Teclas (opcional)");
                    ui.small("Não digite senhas durante a gravação. Uma nova gravação substitui a anterior.");
                });
                ui.group(|ui|{
                    ui.set_width(ui.available_width());ui.label(RichText::new("Reprodução").strong());
                    ui.add(egui::Slider::new(&mut self.settings.speed,0.25..=4.0).step_by(0.25).suffix("×").text("Velocidade"));
                    ui.radio_value(&mut self.settings.macro_infinite,false,"Repetições limitadas");
                    ui.add_enabled(!self.settings.macro_infinite,egui::DragValue::new(&mut self.settings.macro_repeats).range(1..=1000000).suffix(" vezes"));
                    ui.radio_value(&mut self.settings.macro_infinite,true,"Até interromper");
                    ui.horizontal(|ui|{ui.label("Pausa entre repetições");ui.add(egui::DragValue::new(&mut self.settings.macro_pause).range(0..=60000).suffix(" ms"));});
                    ui.checkbox(&mut self.settings.allow_keys,"Permitir reprodução de teclas");
                    ui.checkbox(&mut self.settings.legacy_input,"Entrada legada (compatibilidade)").on_hover_text("APIs antigas do Windows. Não confirmam a entrega dos eventos.");
                });
                ui.horizontal(|ui|{
                    if ui.button("Abrir macro").clicked(){self.open_macro();}
                    if ui.add_enabled(event_count>0,egui::Button::new("Salvar macro")).clicked(){let data=self.engine.macro_copy();self.save_macro(&data);}
                });
                ui.small("Abra apenas macros confiáveis. Nada é salvo automaticamente.");
            });
            if !self.notice.is_empty(){ui.label(RichText::new(&self.notice).color(self.accent()));}
        });
    }
    fn open_macro(&mut self){
        self.settings.hotkeys_paused=true;self.engine.update_settings(&self.settings);
        let selected=rfd::FileDialog::new().add_filter("Macro VicClick",&["json"]).pick_file();
        self.settings.hotkeys_paused=false;self.engine.update_settings(&self.settings);
        if let Some(path)=selected{
            let result=(||->Result<Macro,String>{
                let file=fs::File::open(&path).map_err(|e|e.to_string())?;
                let mut bytes=Vec::new();file.take(MAX_FILE+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
                if bytes.len() as u64>MAX_FILE{return Err("Arquivo maior que 8 MB.".into());}
                let data:Macro=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;data.validate()?;Ok(data)
            })();
            match result{Ok(m)=>{self.settings.allow_keys=false;self.action(Action::Replace(m));self.notice="Macro aberta. Confira as opções antes de reproduzir.".into();},Err(e)=>self.notice=format!("Não foi possível abrir: {e}")}
        }
    }
    fn save_macro(&mut self,data:&Macro){
        self.settings.hotkeys_paused=true;self.engine.update_settings(&self.settings);
        let selected=rfd::FileDialog::new().add_filter("Macro VicClick",&["json"]).set_file_name("macro.json").save_file();
        self.settings.hotkeys_paused=false;self.engine.update_settings(&self.settings);
        if let Some(path)=selected{
            let result=serde_json::to_vec_pretty(data).map_err(|e|e.to_string()).and_then(|bytes|fs::write(path,bytes).map_err(|e|e.to_string()));
            self.notice=match result{Ok(())=>"Macro salva.".into(),Err(e)=>format!("Erro ao salvar: {e}")};
        }
    }
    fn hotkey_window(&mut self,ctx:&egui::Context,s:&Snapshot){
        if !self.shortcuts{return;}
        let mut open=self.shortcuts;let mut apply=false;
        egui::Window::new("Configurar atalhos").open(&mut open).collapsible(false).resizable(false).show(ctx,|ui|{
            ui.label("Atalhos globais F1–F11. F12 sempre interrompe.");
            for (i,label) in ["Iniciar / parar cliques","Gravar / parar","Reproduzir / parar"].iter().enumerate(){ui.horizontal(|ui|{ui.label(*label);egui::ComboBox::from_id_salt(("hotkey",i)).selected_text(key_name(self.pending_keys[i])).show_ui(ui,|ui|{for key in 0x70..=0x7A{ui.selectable_value(&mut self.pending_keys[i],key,key_name(key));}});});}
            let [a,b,c]=self.pending_keys;let valid=a!=b&&a!=c&&b!=c;
            if !valid{ui.colored_label(Color32::from_rgb(200,58,64),"Os três atalhos precisam ser diferentes.");}
            if ui.add_enabled(valid&&s.mode==Mode::Idle,egui::Button::new("Aplicar")).clicked(){apply=true;}
        });
        if apply{let [a,b,c]=self.pending_keys;self.settings.click_key=a;self.settings.record_key=b;self.settings.play_key=c;open=false;}
        self.shortcuts=open;
    }
}
fn number(ui:&mut egui::Ui,value:&mut u32,range:std::ops::RangeInclusive<u32>,unit:&str){ui.add(egui::DragValue::new(value).range(range).suffix(format!(" {unit}")));}
fn theme_name(t:Theme)->&'static str{match t{Theme::Route=>"Rota pixel art",Theme::Classic=>"Clássico",Theme::Dark=>"Escuro"}}
impl eframe::App for VicClick {
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if let Some((x,y))=self.engine.take_pick(){self.settings.x=x;self.settings.y=y;self.settings.fixed=true;}
        let s=self.engine.status();
        if s.mode!=self.last_mode{ctx.send_viewport_cmd(ViewportCommand::Title(format!("VicClick — {}",s.mode.label())));self.last_mode=s.mode;}
        egui::TopBottomPanel::bottom("footer").show(ctx,|ui|{ui.horizontal_wrapped(|ui|{
            let before=self.settings.theme;
            egui::ComboBox::from_id_salt("tema").selected_text(theme_name(before)).show_ui(ui,|ui|{for t in [Theme::Route,Theme::Classic,Theme::Dark]{ui.selectable_value(&mut self.settings.theme,t,theme_name(t));}});
            if before!=self.settings.theme{theme::apply(ctx,self.settings.theme);}
            if ui.checkbox(&mut self.settings.top,"Sempre visível").changed(){ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.settings.top{WindowLevel::AlwaysOnTop}else{WindowLevel::Normal}));}
            if ui.add_enabled(s.mode==Mode::Idle,egui::Button::new("Salvar config.")).clicked(){self.notice=match save_settings(&self.settings){Ok(())=>"Configurações salvas.".into(),Err(e)=>format!("Erro: {e}")};}
        });});
        egui::CentralPanel::default().show(ctx,|ui|self.main_panel(ui,&s));
        self.hotkey_window(ctx,&s);
        if self.recorder {
            let id=ViewportId::from_hash_of("vicclick_recorder");
            let height=if self.compact{190.0}else{540.0};
            let builder=ViewportBuilder::default().with_title(format!("VicClick Recorder — {}",s.mode.label())).with_inner_size([410.0,height]).with_min_inner_size([360.0,185.0]).with_always_on_top();
            ctx.show_viewport_immediate(id,builder,|ctx,class|{
                if class==ViewportClass::Embedded{
                    let mut open=self.recorder;egui::Window::new("VicClick Recorder").open(&mut open).show(ctx,|ui|self.recorder_panel(ui,&s));self.recorder=open;
                }else{
                    if ctx.input(|i|i.viewport().close_requested()){self.recorder=false;}
                    egui::CentralPanel::default().show(ctx,|ui|self.recorder_panel(ui,&s));
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            });
        }
        if !self.recorder&&self.settings.recorder_open{
            self.settings.record_keys=false;self.settings.allow_keys=false;self.settings.legacy_input=false;
            if matches!(s.mode,Mode::Record|Mode::Play){self.action(Action::Stop);}
        }
        self.settings.recorder_open=self.recorder;
        self.settings.hotkeys_paused=self.shortcuts;
        self.engine.update_settings(&self.settings);
        ctx.request_repaint_after(Duration::from_millis(if s.mode==Mode::Idle{150}else{60}));
    }
}
fn settings_path()->Result<std::path::PathBuf,String>{
    let base=std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA indisponível")?;
    Ok(std::path::PathBuf::from(base).join("VicClick").join("settings.json"))
}
fn load_settings()->Settings{
    let result=(||->Result<Settings,String>{let path=settings_path()?;let bytes=fs::read(path).map_err(|e|e.to_string())?;let settings:Settings=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;settings.valid()?;Ok(settings)})();
    result.unwrap_or_default()
}
fn save_settings(settings:&Settings)->Result<(),String>{
    settings.valid()?;let path=settings_path()?;if let Some(dir)=path.parent(){fs::create_dir_all(dir).map_err(|e|e.to_string())?;}
    let bytes=serde_json::to_vec_pretty(settings).map_err(|e|e.to_string())?;fs::write(path,bytes).map_err(|e|e.to_string())
}
