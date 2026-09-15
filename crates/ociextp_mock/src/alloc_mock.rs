use std::{
    alloc::{AllocError, Allocator, Layout},
    ptr::NonNull,
    sync::Mutex,
};

pub struct BumpAllocator {
    memory: BumpMemory,
}

const MEMORY_SIZE: usize = 1024 * 4;

struct BumpMemory {
    buffer: Mutex<[u8; MEMORY_SIZE]>, // Pre-allocated memory buffer
    offset: Mutex<usize>,             // Current allocation offset
}

impl BumpAllocator {
    pub const fn new() -> Self {
        Self {
            memory: BumpMemory {
                buffer: Mutex::new([0; MEMORY_SIZE]),
                offset: Mutex::new(0),
            },
        }
    }
}

unsafe impl Allocator for BumpAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        println!(
            "\nLock for {}, align: {}",
            layout.size(),
            align_of_val(&self.memory.buffer)
        );
        #[allow(clippy::clone_on_copy)]
        let start = self.memory.offset.lock().unwrap().clone();
        let end = start + layout.size();

        if end > self.memory.buffer.lock().unwrap().len() {
            Err(AllocError)
        } else {
            *self.memory.offset.lock().unwrap() = end;
            println!("Allocated {} from {start} to {}", end - start, end - 1);
            let slice = &mut self.memory.buffer.lock().unwrap()[start..end];
            Ok(NonNull::from(slice))
        }
    }

    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _layout: Layout) {
        // No-op: deallocation is unsupported in a bump allocator.
    }
}
