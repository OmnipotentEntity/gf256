use nix::unistd::{fork, ForkResult, Pid};
use nix::sys::ptrace;
//use std::mem::transmute;
use std::ptr::read_volatile;

mod gf256;

const BUF_SIZE: usize = 1024;

static mut SCRATCH: [u8; BUF_SIZE] = [0; BUF_SIZE];
static mut SCRATCH_USE: bool = true;
static mut OTHER_ATTACH: bool = false;

fn main() {
    let ppid = Pid::this();

    match unsafe{fork()} {
        Ok(ForkResult::Parent { child, .. }) => {
            match ptrace::seize(child, ptrace::Options::empty()) {
                Ok(_) => parent_fn(ppid, child),
                Err(_) => println!("ptrace parent -> child failed"),
            }
        }
        Ok(ForkResult::Child) => {
            let child = Pid::this();
            match ptrace::seize(child, ptrace::Options::empty()) {
                Ok(_) => child_fn(ppid, child),
                Err(_) => println!("ptrace child -> parent failed"),
            }
        }
        Err(_) => println!("Fork failed"),
    }
}

fn parent_fn(ppid: Pid, cpid: Pid) {
    println!("Hi, parent");
}

fn child_fn(ppid: Pid, cpid: Pid) {
    println!("Hi, child");
}
