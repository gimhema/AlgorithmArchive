use std::ptr::NonNull;
use std::path::*;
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
    heap_area : Memory,
}

impl Process
{
    pub fn create() -> Self {
        return Process { heap_area: Memory::create_empty() }
    }

    pub fn run(&mut self, process_name : PathBuf) {

        // process_name 실행

        // 프로세스가 최초로 적재중인 주소들을 로드한다.

        // 프로세스의 가변힙들을 계속 감시한다.
        self.check_heap();
    }

    pub fn check_heap(&mut self)
    {
        loop {
            // 프로세스가 죽을때까지 힙을감시한다.
            // if 프로세스가 죽었다면
            {
                break;
            }

            // 새로운 힙의 영역이 추가되었다면
            // 푸시한다

            // 해제된 힙의 영역이 있다면
            // 제거한다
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