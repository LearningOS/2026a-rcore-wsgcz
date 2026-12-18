# Lab 1 实验报告（Chapter 3：多道程序与分时多任务）

## 一、功能总结（200 字以内，不要贴代码）

本实验在分时多任务内核基础上实现了 `sys_trace`（410 号）系统调用及按任务统计调用次数的功能：在任务控制块中扩展计数数组，在内核系统调用入口先累加当前任务对应编号的次数（保证 `sys_trace` 自身也计入统计），并在 `sys_trace` 中实现单字节读取、单字节写入及调用次数查询（非法请求返回 -1），通过了全部测例。

---

## 二、简答作业

### 1. U 态非法操作测试（`ch2b_bad_*.rs`）

请运行三个测例 `ch2b_bad_address.rs`、`ch2b_bad_instructions.rs`、`ch2b_bad_register.rs`，描述程序出错行为，并注明所使用的 SBI 及其版本：

- **`ch2b_bad_address`**：
  PageFault in application, bad addr = 0x0, bad instruction = 0x804003a4, kernel killed it.
  地址无效，访存时发生pagefault。

- **`ch2b_bad_instructions`**：
IllegalInstruction in application, kernel killed it.
在 U 态执行特权指令 sret，不符合权限，报错。
  
- **`ch2b_bad_register`**：
IllegalInstruction in application, kernel killed it.
在 U 态用 csrr 读取特权寄存器 sstatus，不符合权限，报错。
  

- **使用的 SBI 及版本**：`RustSBI 0.4.1`

---

### 2. 深入理解 `os/src/trap/trap.S`（`__alltraps` 与 `__restore`）

1. **L40：刚进入 `__restore` 时，`sp` 代表了什么值？请指出 `__restore` 的两种使用情景。**
   sp 指向当前任务内核栈上 `TrapContext` 的起始地址（栈顶）。
   使用场景：1）发生 Trap 进入内核处理完成后返回用户态；2）首次启动新用户任务时，在内核栈上构造好初始 `TrapContext` 并设置 `TaskContext` 的返回地址为 `__restore`，通过任务切换首次进入用户态。

2. **L43–L48：这几行汇编代码特殊处理了哪些寄存器？这些寄存器的值对于进入用户态有何意义？请分别解释。**
   ```asm
   ld t0, 32*8(sp)
   ld t1, 33*8(sp)
   ld t2, 2*8(sp)
   csrw sstatus, t0
   csrw sepc, t1
   csrw sscratch, t2
   ```
   `sstatus`（其中的 `SPP` 位设为 U 态，`SPIE` 控制返回后中断使能）决定了执行 `sret` 后的特权级与状态；`sepc` 保存用户态恢复后继续执行的下一条指令地址；`sscratch` 先暂存从上下文中取出的用户栈指针，供后面与 `sp` 交换从而找回用户栈。

3. **L50–L56：为何跳过了 `x2` 和 `x4`？**
   ```asm
   ld x1, 1*8(sp)
   ld x3, 3*8(sp)
   .set n, 5
   .rept 27
      LOAD_GP %n
      .set n, n+1
   .endr
   ```
   当前实验里的用户程序不使用线程指针 tp 寄存器。
   sp是因为后面再用sscratch进行恢复，现在还要继续使用。

4. **L60：`csrrw sp, sscratch, sp` 该指令之后，`sp` 和 `sscratch` 中的值分别有什么意义？**
   sp中的值是用户栈的地址，sscratch的值是内核栈的地址。

5. **`__restore` 中发生状态切换在哪一条指令？为何该指令执行之后会进入用户态？**
   `sret`。因为 `sstatus` 中 `SPP` 位保存的之前的状态是用户态，`sret` 会根据 `sstatus` 将 CPU 特权级切回 U 态，并将 `pc` 设为 `sepc` 继续执行用户程序。

6. **L13：`csrrw sp, sscratch, sp` 该指令之后，`sp` 和 `sscratch` 中的值分别有什么意义？**
   sp中的值是内核栈的地址，sscratch中的值是用户栈的地址。

7. **从 U 态进入 S 态是哪一条指令发生的？**
   ecall或者触发异常的指令以及正常执行期间发生了外部中断。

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
