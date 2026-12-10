//! Camada Win32 sem drivers nem privilégio de administrador.
use crate::model::MouseButton;
#[repr(C)] struct Point { x:i32, y:i32 }
#[repr(C)] #[derive(Clone,Copy)] struct MouseInput { dx:i32,dy:i32,data:u32,flags:u32,time:u32,extra:usize }
#[repr(C)] #[derive(Clone,Copy)] struct KeyInput { vk:u16,scan:u16,flags:u32,time:u32,extra:usize }
#[repr(C)] #[derive(Clone,Copy)] union InputData { mouse:MouseInput, key:KeyInput }
#[repr(C)] #[derive(Clone,Copy)] struct Input { kind:u32, data:InputData }
#[link(name="user32")]
extern "system" {
    fn GetAsyncKeyState(vk:i32)->i16;
    fn GetCursorPos(p:*mut Point)->i32;
    fn SetCursorPos(x:i32,y:i32)->i32;
    fn SendInput(count:u32,inputs:*const Input,size:i32)->u32;
    fn MapVirtualKeyW(code:u32,map_type:u32)->u32;
    fn keybd_event(vk:u8,scan:u8,flags:u32,extra:usize);
    fn mouse_event(flags:u32,dx:u32,dy:u32,data:u32,extra:usize);
}
pub fn down(vk:u8)->bool { unsafe { GetAsyncKeyState(vk as i32) < 0 } }
pub fn cursor()->Option<(i32,i32)> { let mut p=Point{x:0,y:0}; if unsafe{GetCursorPos(&mut p)}!=0 {Some((p.x,p.y))} else {None} }
pub fn move_to(x:i32,y:i32)->Result<(),String> { if unsafe{SetCursorPos(x,y)}!=0 {Ok(())} else {Err("Não foi possível mover o cursor.".into())} }
fn send(inputs:&[Input])->Result<(),String> { let n=unsafe{SendInput(inputs.len() as u32,inputs.as_ptr(),std::mem::size_of::<Input>() as i32)}; if n==inputs.len() as u32 {Ok(())}else{Err("O Windows bloqueou ou não concluiu a entrada.".into())} }
fn mouse_input(button:MouseButton,down:bool)->Input {
    let flags=match (button,down) { (MouseButton::Left,true)=>0x0002,(MouseButton::Left,false)=>0x0004,(MouseButton::Right,true)=>0x0008,(MouseButton::Right,false)=>0x0010,(MouseButton::Middle,true)=>0x0020,(MouseButton::Middle,false)=>0x0040 };
    Input{kind:0,data:InputData{mouse:MouseInput{dx:0,dy:0,data:0,flags,time:0,extra:0}}}
}
pub fn mouse(button:MouseButton,down:bool)->Result<(),String> {send(&[mouse_input(button,down)])}
pub fn click(button:MouseButton)->Result<(),String> { let result=send(&[mouse_input(button,true),mouse_input(button,false)]); if result.is_err(){let _=mouse(button,false);} result }
// A API permite representar a tecla por código de posição, mantendo SendInput.
fn keyboard_input(vk:u8,down:bool,mapped:u32)->KeyInput {
    let up=if down{0}else{2};
    let prefix=mapped >> 8;
    let scan=(mapped & 0xff) as u16;
    if scan!=0 && (prefix==0 || prefix==0xE0) {
        KeyInput{vk:0,scan,flags:up|0x0008|if prefix==0xE0{1}else{0},time:0,extra:0}
    } else {
        let extended=matches!(vk,0x21..=0x28|0x2D..=0x2E|0x6F|0xA3|0xA5);
        KeyInput{vk:vk as u16,scan:0,flags:up|if extended{1}else{0},time:0,extra:0}
    }
}
pub fn key(vk:u8,down:bool)->Result<(),String> {
    let mapped=unsafe{MapVirtualKeyW(vk as u32,4)};
    send(&[Input{kind:1,data:InputData{key:keyboard_input(vk,down,mapped)}}])
}
// Modo legado opcional: APIs Win32 documentadas, sem privilégios adicionais.
// Essas funções não retornam confirmação de entrega.
pub fn macro_key(vk:u8,down:bool,legacy:bool)->Result<(),String>{
    if !legacy {return key(vk,down);}
    let mapped=unsafe{MapVirtualKeyW(vk as u32,4)};
    let (scan,flags)=legacy_key_fields(mapped,down);
    unsafe{keybd_event(vk,scan,flags,0);}
    Ok(())
}
fn legacy_key_fields(mapped:u32,down:bool)->(u8,u32){
    (mapped as u8,(if down{0}else{2}) | (if mapped>>8==0xE0{1}else{0}))
}
pub fn macro_mouse(button:MouseButton,down:bool,legacy:bool)->Result<(),String>{
    if !legacy{return mouse(button,down);}
    let flags=unsafe{mouse_input(button,down).data.mouse.flags};
    unsafe{mouse_event(flags,0,0,0,0);}
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn legacy_flags(){assert_eq!(legacy_key_fields(0x13,true),(0x13,0));assert_eq!(legacy_key_fields(0x13,false),(0x13,2));assert_eq!(legacy_key_fields(0xE04D,false),(0x4D,3));}
    #[test] fn input_layout(){assert_eq!(std::mem::size_of::<Input>(),if cfg!(target_pointer_width="64"){40}else{28});}
    #[test] fn scan_press_release(){let a=keyboard_input(0x52,true,0x13);let b=keyboard_input(0x52,false,0x13);assert_eq!((a.vk,a.scan,a.flags),(0,0x13,8));assert_eq!((b.vk,b.scan,b.flags),(0,0x13,10));}
    #[test] fn extended_scan(){let k=keyboard_input(0x27,false,0xE04D);assert_eq!((k.vk,k.scan,k.flags),(0,0x4D,11));}
    #[test] fn unmapped_fallback(){let k=keyboard_input(0x52,false,0);assert_eq!((k.vk,k.scan,k.flags),(0x52,0,2));}
}
