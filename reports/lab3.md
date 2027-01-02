# Lab 3 实验报告（Chapter 5：进程及进程管理）

## 一、功能总结（200 字以内，不要贴代码）

本实验在支持进程管理与动态调度的内核基础上，完成了三部分工作：将上一章的 `sys_get_time`、`sys_mmap`、`sys_munmap` 迁移适配到新的 `TaskControlBlock` 与 `Processor` 结构；实现了 `sys_spawn` 系统调用，直接基于 ELF 创建新进程并建立父子链接后加入就绪队列；实现了 `stride` 调度算法（含回环比较与 `wrapping_add` 防溢出更新）及 `sys_set_priority` 系统调用（优先级须 ≥ 2，否则返回 -1）。

---

## 二、简答作业

### 1. stride 调度算法的溢出问题

1. **实际情况是轮到 p1 执行吗？为什么？**
   不是，因为p2溢出后变成了5，反而更小


`我们之前要求进程优先级 >= 2 其实就是为了解决这个问题。可以证明， 在不考虑溢出的情况下 , 在进程优先级全部 >= 2 的情况下，如果严格按照算法执行，那么 STRIDE_MAX – STRIDE_MIN <= BigStride / 2。`
2. **为什么？尝试简单说明（不要求严格证明）。**
因为每一次都是挑最小的stride进行调度，而 prior >= 2,step = BigStride / prior，step <= BigStride / 2, 即stride最大和最小的差小于等于 BigStride / 2
   

3. **已知以上结论，考虑溢出的情况下，可以为 Stride 设计特别的比较器，让 BinaryHeap<Stride> 的 pop 方法能返回真正最小的 Stride。补全下列代码中的 partial_cmp 函数，假设两个 Stride 永远不会相等.**

    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    let diff = self.0.wrapping_sub(other.0) as i64;
    if diff < 0 {
        Some(Ordering::Greater)
    } else {
        Some(Ordering::Less)
    }
}

---

## 三、荣誉准则

1. 在完成本次实验的过程（含此前学习的过程）中，我曾分别与以下各位就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：

   无

2. 此外，我也参考了以下资料，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：

   `rCore-Tutorial-Guide`、`rCore-Tutorial-Book-v3`

3. 我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。
   我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。
4. 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。
   我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。
   我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。
   我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。

---
