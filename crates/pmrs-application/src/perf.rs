//! Lightweight performance/load test (latency percentiles, error rate, RPS).（中文说明：加载、错误）
use pmrs_domain::model::Request; // 引入依赖
use pmrs_domain::variables::VarContext; // 引入依赖
use pmrs_infra_http::http; // 引入依赖
use std::sync::{Arc, Mutex}; // 引入依赖
use std::time::Instant; // 引入依赖
pub struct PerfReport { // 定义结构体 PerfReport
    // 结构体 PerfReport
    pub total: usize,       // 字段 total
    pub concurrency: usize, // 字段 concurrency
    pub ok: usize,          // 字段 ok
    pub err: usize,         // 字段 err
    pub rps: f64,           // 字段 rps
    pub mean_ms: f64,       // 字段 mean_ms
    pub p50: u128,          // 字段 p50
    pub p90: u128,          // 字段 p90
    pub p99: u128,          // 字段 p99
    pub max_ms: u128,       // 字段 max_ms
} // 块结束
fn pct(sorted: &[u128], p: f64) -> u128 { // 定义函数 pct
    // 函数 pct
    if sorted.is_empty() { // 条件判断
        // 条件分支
        return 0; // 返回
    } // 块结束
    let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize; // 变量 idx
    sorted[idx.min(sorted.len() - 1)] // 语句
} // 块结束
pub fn run( // 定义公开函数 run
    // 函数 run
    req: &Request,      // 字段 req
    ctx: &VarContext,   // 字段 ctx
    iterations: usize,  // 字段 iterations
    concurrency: usize, // 字段 concurrency
    timeout_secs: u64,  // 字段 timeout_secs
) -> PerfReport { // 执行语句
    // 语句
    let req = Arc::new(req.clone()); // 变量 req
    let ctx = Arc::new(ctx.clone()); // 变量 ctx
                                     // A load test is still a local tool: cap worker threads so a typo such as（中文说明：加载、读取）
                                     // `--concurrency 18446744073709551615` cannot exhaust an older machine.（中文说明）
    let conc = concurrency.clamp(1, 256).min(iterations.max(1)); // 变量 conc
    let lat = Arc::new(Mutex::new(Vec::<u128>::new())); // 变量 lat
    let errs = Arc::new(Mutex::new(0usize)); // 变量 errs
    let start = Instant::now(); // 变量 start
    let mut handles = Vec::new(); // 变量 handles
    let base = iterations / conc; // 变量 base
    let rem = iterations % conc; // 变量 rem
    for t in 0..conc { // 遍历循环
        // 循环
        let count = base + if t < rem { 1 } else { 0 }; // 变量 count
        let req = req.clone(); // 变量 req
        let ctx = ctx.clone(); // 变量 ctx
        let lat = lat.clone(); // 变量 lat
        let errs = errs.clone(); // 变量 errs
        handles.push(std::thread::spawn(move || { // 执行语句
            // 语句
            for _ in 0..count { // 遍历循环
                // 循环
                let s = Instant::now(); // 变量 s
                match http::execute(&req, &ctx, timeout_secs) { // 模式匹配分支
                    // 分支匹配
                    Ok(_) => lat.lock().unwrap().push(s.elapsed().as_millis()), // 匹配分支
                    Err(_) => *errs.lock().unwrap() += 1,                       // 匹配分支
                } // 块结束
            } // 块结束
        })); // 语句
    } // 块结束
    for h in handles { // 遍历循环
        // 循环
        let _ = h.join(); // 变量 _
    } // 块结束
    let elapsed = start.elapsed().as_secs_f64(); // 变量 elapsed
    let mut lats = Arc::try_unwrap(lat) // 声明可变变量 lats
        .map(|m| m.into_inner().unwrap()) // 映射转换值
        .unwrap_or_default(); // 变量 lats
    lats.sort_unstable(); // 语句
    let ok = lats.len(); // 变量 ok
    let err = Arc::try_unwrap(errs) // 绑定变量 err
        .map(|m| m.into_inner().unwrap()) // 映射转换值
        .unwrap_or(0); // 变量 err
    let mean = if ok > 0 { // 绑定变量 mean
        // 变量 mean
        lats.iter().sum::<u128>() as f64 / ok as f64 // 语句
    } else { // 否则分支
        // 语句
        0.0 // 语句
    }; // 块结束
    PerfReport { // 构造或分支 PerfReport
        // 语句
        total: iterations, // 字段 total
        concurrency: conc, // 字段 concurrency
        ok,                // 语句
        err,               // 语句
        rps: if elapsed > 0.0 { // 字段/参数 rps
            ok as f64 / elapsed // 执行语句
        } else { // 否则分支
            0.0 // 执行语句
        }, // 字段 rps
        mean_ms: mean,     // 字段 mean_ms
        p50: pct(&lats, 0.50), // 字段 p50
        p90: pct(&lats, 0.90), // 字段 p90
        p99: pct(&lats, 0.99), // 字段 p99
        max_ms: lats.last().copied().unwrap_or(0), // 字段 max_ms
    } // 块结束
} // 块结束
