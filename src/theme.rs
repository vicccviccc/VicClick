use crate::model::Theme;
use eframe::egui::{self, Color32, Rect, Pos2, Vec2, Stroke, CornerRadius};

pub fn apply(ctx:&egui::Context,theme:Theme){
    let dark=theme==Theme::Dark;
    let mut v=if dark{egui::Visuals::dark()}else{egui::Visuals::light()};
    if theme==Theme::Route {
        v.panel_fill=Color32::from_rgb(236,242,220);
        v.window_fill=v.panel_fill;
        v.extreme_bg_color=Color32::from_rgb(255,253,231);
        v.override_text_color=Some(Color32::from_rgb(38,62,48));
        v.widgets.noninteractive.bg_stroke=Stroke::new(1.0,Color32::from_rgb(92,129,89));
        v.widgets.inactive.bg_fill=Color32::from_rgb(217,230,197);
        v.widgets.hovered.bg_fill=Color32::from_rgb(190,220,161);
        v.widgets.active.bg_fill=Color32::from_rgb(163,207,134);
        v.selection.bg_fill=Color32::from_rgb(159,205,133);
        for w in [&mut v.widgets.noninteractive,&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active,&mut v.widgets.open]{
            w.corner_radius=CornerRadius::same(2);
        }
    }
    let t=if dark{egui::Theme::Dark}else{egui::Theme::Light};
    ctx.set_theme(t);ctx.set_visuals_of(t,v);
    let mut s=(*ctx.style()).clone();
    s.spacing.item_spacing=Vec2::new(8.0,7.0);
    s.spacing.button_padding=Vec2::new(10.0,5.0);
    ctx.set_style(s);
}

// Cenário original, somente na faixa superior. Coordenadas inteiras preservam o pixel art.
pub fn route(ui:&mut egui::Ui,active:bool) {
    let width=ui.available_width().max(1.0);
    let (rect,_)=ui.allocate_exact_size(Vec2::new(width,72.0),egui::Sense::hover());
    let p=ui.painter_at(rect);
    let px=4.0;
    let cols=(width/px).ceil() as i32;
    let draw=|x:i32,y:i32,w:i32,h:i32,c:[u8;3]|{
        let r=Rect::from_min_size(Pos2::new(rect.left()+x as f32*px,rect.top()+y as f32*px),Vec2::new(w as f32*px,h as f32*px));
        p.rect_filled(r,0.0,Color32::from_rgb(c[0],c[1],c[2]));
    };
    draw(0,0,cols,18,[106,195,129]);
    for x in 0..cols {
        for y in 0..18 {
            let n=(x*17+y*31+x*y*3)%37;
            if n==2 {draw(x,y,1,1,[132,216,142]);}
            if n==8 {draw(x,y,1,1,[76,166,110]);}
        }
    }
    draw(0,12,cols,5,[201,169,103]);
    draw(0,13,cols,3,[244,216,151]);
    let lake=cols-23;
    draw(lake,1,20,8,[46,112,105]);
    draw(lake+1,2,18,6,[74,170,212]);
    for x in (lake+2..lake+18).step_by(5){draw(x,3,3,1,[129,214,231]);}
    for x in (2..(cols-25).max(2)).step_by(10) {
        draw(x+3,8,3,3,[118,77,47]);
        draw(x+1,2,7,7,[34,105,69]);
        draw(x,4,9,4,[34,105,69]);
        draw(x+2,1,5,2,[68,153,78]);
        draw(x+1,3,6,4,[68,153,78]);
        draw(x+2,2,4,3,[142,202,92]);
        draw(x+3,2,2,1,[190,228,126]);
    }
    let x=(cols/2).max(1);
    draw(x,10,3,2,[48,63,78]);draw(x,9,3,1,[230,82,66]);
    draw(x,12,3,2,[239,196,151]);draw(x,14,3,2,[59,100,159]);draw(x,16,1,1,[42,48,58]);draw(x+2,16,1,1,[42,48,58]);
    draw(cols-3,1,2,2,if active{[245,199,73]}else{[228,244,218]});
}
