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
pub fn key(vk:u8,down:bool)->Result<(),String> {
    let extended=matches!(vk,0x21..=0x28|0x2D..=0x2E|0x6F|0xA3|0xA5);
    let flags=(if down{0}else{2}) | (if extended{1}else{0});
    send(&[Input{kind:1,data:InputData{key:KeyInput{vk:vk as u16,scan:0,flags,time:0,extra:0}}}])
}
#[cfg(test)] mod tests {use super::*; #[test] fn input_layout(){assert_eq!(std::mem::size_of::<Input>(),if cfg!(target_pointer_width="64"){40}else{28});}}
