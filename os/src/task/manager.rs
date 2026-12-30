//!Implementation of [`TaskManager`]
use super::TaskControlBlock;
use crate::config::BIG_STRIDE;
use crate::sync::UPSafeCell;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use lazy_static::*;
///A array of `TaskControlBlock` that is thread-safe
pub struct TaskManager {
    ready_queue: VecDeque<Arc<TaskControlBlock>>,
}

/// A simple FIFO scheduler.
impl TaskManager {
    ///Creat an empty TaskManager
    pub fn new() -> Self {
        Self {
            ready_queue: VecDeque::new(),
        }
    }
    /// Add process back to ready queue
    pub fn add(&mut self, task: Arc<TaskControlBlock>) {
        self.ready_queue.push_back(task);
    }
    /// Take a process out of the ready queue
    pub fn fetch(&mut self) -> Option<Arc<TaskControlBlock>> {
        self.ready_queue.pop_front()
    }

    /// Take the next process to run out of the ready queue according to stride schedule algorithm
    pub fn fetch_next(&mut self) -> Option<Arc<TaskControlBlock>> {
        if self.ready_queue.is_empty() {
            return None;
        }
        let mut min_idx = 0;
        let mut min_stride = self.ready_queue[0].inner_exclusive_access().stride;
        for (i, task) in self.ready_queue.iter().enumerate().skip(1) {
            let s = task.inner_exclusive_access().stride;
            // 回环比较：s 真正小于 min_stride
            if (s.wrapping_sub(min_stride) as i64) < 0 {
                min_stride = s;
                min_idx = i;
            }
        }
        let next_task = self.ready_queue.remove(min_idx)?;
        // 选中后更新 stride += pass
        let mut inner = next_task.inner_exclusive_access();
        let pass = BIG_STRIDE / inner.priro;
        inner.stride = inner.stride.wrapping_add(pass);
        drop(inner);
        Some(next_task)
    }
}

lazy_static! {
    /// TASK_MANAGER instance through lazy_static!
    pub static ref TASK_MANAGER: UPSafeCell<TaskManager> =
        unsafe { UPSafeCell::new(TaskManager::new()) };
}

/// Add process to ready queue
pub fn add_task(task: Arc<TaskControlBlock>) {
    //trace!("kernel: TaskManager::add_task");
    TASK_MANAGER.exclusive_access().add(task);
}

/// Take a process out of the ready queue
#[allow(unused)]
pub fn fetch_task() -> Option<Arc<TaskControlBlock>> {
    //trace!("kernel: TaskManager::fetch_task");
    TASK_MANAGER.exclusive_access().fetch()
}

/// Take a process out of the ready queue according to stride schedule algorithm
pub fn fetch_next_task() -> Option<Arc<TaskControlBlock>> {
    //trace!("kernel: TaskManager::fetch_task");
    TASK_MANAGER.exclusive_access().fetch_next()
}