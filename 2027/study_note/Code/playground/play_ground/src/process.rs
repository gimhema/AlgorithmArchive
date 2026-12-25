use std::ptr::NonNull;
use std::fs::File;
use std::io::Read;
use std::os::fd::FromRawFd;
use std::process::Command;
use std::path::PathBuf;
use std::collections::HashMap;
struct Memory
{
    ptrs : HashMap<NonNull<u8>, usize>,
}

impl Memory
{
    pub fn create_empty() -> Self {
        return Memory { ptrs: HashMap::new() }
    }
}

pub struct Process
{
    heap: HashMap<usize, usize>,
}

impl Process
{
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

    pub fn check_heap(&mut self, mut rd: File)
    {
        let mut b = [0u8, 32];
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

//     // 힙 블록 주소 등록
//     pub fn register_ptr(&mut self, ptr: *mut u8) {
//         if let Some(non_null_ptr) = NonNull::new(ptr) {
//             self.heap_ptrs.push(non_null_ptr);
//         }
//     }

//     // 등록된 주소 목록 순회 예시
//     pub fn print_all_addresses(&self) {
//         for (idx, ptr) in self.heap_ptrs.iter().enumerate() {
//             println!("Block {}: {:p}", idx, ptr.as_ptr());
//         }
//     }
// }