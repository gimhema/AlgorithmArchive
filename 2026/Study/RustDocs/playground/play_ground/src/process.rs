use std::ptr::NonNull;

struct Memory
{
    ptrs : Vec<NonNull<u8>>,
}

impl Memory
{
    pub fn create_empty() -> Self {
        return Memory { ptrs: Vec::new() }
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