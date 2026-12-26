use std::ptr::NonNull;
use std::fs::File;
use std::io::Read;
use std::os::fd::FromRawFd;
use std::process::Command;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::path::PathBuf;
use std::collections::HashMap;

type Memory = HashMap<usize, usize>;

pub struct Process
{
    child: Child,
    heap: Arc<Mutex<Memory>>,
    monitor: Option<JoinHandle<()>>,
}

impl Process
{
    pub fn spawn(path: PathBuf, hook_so: &str) -> std::io::Result<Self> {
        let mut fds = [0i32, 2];

        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let rd = unsafe { File::from_raw_fd(fds[0]) };

        let child = Command::new(path)
            .env("LD_PRELOAD", hook_so)
            .env("HEAPHOOK_FD", fds[1].to_string())
            .spawn();

        unsafe { (libc::close(fds[1])) };
        let child = child?;

        let heap = Arc::new(Mutex::new(Memory::new()));
        let shared = Arc::clone(&heap);
        let monitor = thread::spawn(move || check_heap(rd, shared));

        Ok(Process { child, heap, monitor: Some(monitor) })

    }

    pub fn create() -> Self {
        return Process { heap: HashMap::new() }
    }

    pub fn run(&mut self, process_name : PathBuf, hook_so : &str) {
        // process_name 실행
        let mut fds = [0i32; 2];
        unsafe {
            libc::pipe(fds.as_mut_ptr())
        };

        // 프로세스가 최초로 적재중인 주소들을 로드한다.
        let mut child = Command::new(process_name)
        .env("LD_PRELOAD", hook_so)
        .env("HEAPHOOK_FD", fds[1].to_string())
        .spawn()
        .unwrap();

        unsafe { libc::close(fds[1]) };
        // 프로세스의 가변힙들을 계속 감시한다.
        self.check_heap(unsafe { File::from_raw_fd(fds[0]) });
        child.wait().unwrap();
    }

    fn check_heap(mut rd: File, heap: Arc<Mutex<Memory>>)
    {
        let mut b = [0u8; 32];
        while rd.read_exact(&mut b).is_ok() {
            let w = |i: usize| u64::from_le_bytes(b[i * 8..][..8].try_into().unwrap()) as usize;
            match w(0) {
                1 => { self.heap.insert(w(1), w(2)); }                  // malloc/calloc
                2 => { self.heap.remove(&w(1)); }                       // free
                3 => { self.heap.remove(&w(3)); self.heap.insert(w(1), w(2)); } // realloc
                _ => {}
            }
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(handle) = self.monitor.take() {
            let _ = handle.join();
        }
    }
}