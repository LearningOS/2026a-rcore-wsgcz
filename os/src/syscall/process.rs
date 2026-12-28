//! Process management syscalls
use crate::task::{change_program_brk, current_user_token, exit_current_and_run_next, suspend_current_and_run_next, syscall_get, task_mmap, task_munmap};
use crate::timer::get_time_us;
use crate::mm::{translated_byte_buffer, PageTable, VirtAddr, PTEFlags};

#[repr(C)]
#[derive(Debug)]
pub struct TimeVal {
    pub sec: usize,
    pub usec: usize,
}

/// task exits and submit an exit code
pub fn sys_exit(_exit_code: i32) -> ! {
    trace!("kernel: sys_exit");
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// current task gives up resources for other tasks
pub fn sys_yield() -> isize {
    trace!("kernel: sys_yield");
    suspend_current_and_run_next();
    0
}

/// YOUR JOB: get time with second and microsecond
/// HINT: You might reimplement it with virtual memory management.
/// HINT: What if [`TimeVal`] is splitted by two pages ?
pub fn sys_get_time(_ts: *mut TimeVal, _tz: usize) -> isize {
    trace!("kernel: sys_get_time");
    let us = get_time_us();
    let mut buffer_vec = translated_byte_buffer(current_user_token(), _ts as *const u8, core::mem::size_of::<TimeVal>());
    if buffer_vec.len() == 1 {
        let ts = buffer_vec[0].as_mut_ptr() as *mut TimeVal;
        unsafe {
            *ts = TimeVal {
                sec: us / 1_000_000,
                usec: us % 1_000_000,
            };
        }
    } else {
        let ts = TimeVal {
            sec: us / 1_000_000,
            usec: us % 1_000_000,
        };
        let src = unsafe {
            core::slice::from_raw_parts(
                &ts as *const TimeVal as *const u8,
                core::mem::size_of::<TimeVal>(),
            )
        };
        let first_len = buffer_vec[0].len();
        buffer_vec[0].copy_from_slice(&src[..first_len]);
        buffer_vec[1].copy_from_slice(&src[first_len..]);
    }
    0
}

/// TODO: Finish sys_trace to pass testcases
/// HINT: You might reimplement it with virtual memory management.
pub fn sys_trace(_trace_request: usize, _id: usize, _data: usize) -> isize {
    if _trace_request == 2 {
        return syscall_get(_id) as isize;
    }
    let page_table = PageTable::from_token(current_user_token());
    let Some(pte) = page_table.translate(VirtAddr::from(_id).floor()) else {
        return -1;
    };
    if _trace_request == 0 {
        if !(pte.is_valid() && pte.readable() && pte.flags().contains(PTEFlags::U)) {
            return -1;
        }
        let buffer_vec = translated_byte_buffer(current_user_token(), _id as *const u8, core::mem::size_of::<u8>());
        return buffer_vec[0][0] as isize;
    } else if _trace_request == 1 {
        if !(pte.is_valid() && pte.writable() && pte.flags().contains(PTEFlags::U)) {
            return -1;
        }
        let mut buffer_vec = translated_byte_buffer(current_user_token(), _id as *const u8, core::mem::size_of::<u8>());
        buffer_vec[0][0] = _data as u8;
        return 0;
    }  
    return -1;
}

// YOUR JOB: Implement mmap.
pub fn sys_mmap(_start: usize, _len: usize, _port: usize) -> isize {
    trace!("kernel: sys_mmap NOT IMPLEMENTED YET!");
    
    // start 没有按页大小对齐
    if _start & 0xfff != 0 {
        return -1;
    }

    // prot & !0x7 != 0 (prot 其余位必须为0)
    if _port & !0x7 != 0 {
        return -1;
    }

    // prot & 0x7 = 0 (这样的内存无意义)
    if _port & 0x7 == 0 {
        return -1;
    }

    let page_table = PageTable::from_token(current_user_token());

    // [start, start + len) 中存在已经被映射的页
    let start_vpn = VirtAddr::from(_start).floor().0;
    let end_vpn = VirtAddr::from(_start + _len).ceil().0;
    for page in start_vpn..end_vpn {
        let pte = page_table.translate(page.into());
        if pte.is_some() {
            if pte.unwrap().is_valid() {
                return -1;
            }
        }
    }

    task_mmap(VirtAddr::from(_start), VirtAddr::from(_start + _len), _port);
    
    0
    // 物理内存不足
}

// YOUR JOB: Implement munmap.
pub fn sys_munmap(_start: usize, _len: usize) -> isize {
    trace!("kernel: sys_munmap NOT IMPLEMENTED YET!");

    if _start & 0xfff != 0 {
        return -1;
    }

    let page_table = PageTable::from_token(current_user_token());

    // [start, start + len) 中存在未被映射的虚存。
    let start_vpn = VirtAddr::from(_start).floor().0;
    let end_vpn = VirtAddr::from(_start + _len).ceil().0;
    for page in start_vpn..end_vpn {
        let pte = page_table.translate(page.into());
        if pte.is_none() {
            return -1;
        } else if !pte.unwrap().is_valid() {
            return -1;
        }
    }

    task_munmap(VirtAddr::from(_start), VirtAddr::from(_start + _len));
    0
}
/// change data segment size
pub fn sys_sbrk(size: i32) -> isize {
    trace!("kernel: sys_sbrk");
    if let Some(old_brk) = change_program_brk(size) {
        old_brk as isize
    } else {
        -1
    }
}
