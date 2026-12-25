fn transform(x: i64) -> i64 { x * 3 + 1 }

fn main() {
    let workload = std::env::args().nth(1).unwrap_or_default();
    let checksum: i64 = match workload.as_str() {
        "numeric" => { let mut s = 0; for i in 0..50_000_000i64 { s += i; } s }
        "calls" => { let mut s = 0; for i in 0..10_000_000i64 { s += transform(i); } s }
        "array" => { let mut a = Vec::new(); for i in 0..1_000_000i64 { a.push(i); } a.iter().sum() }
        "object" => { let mut x = 0; let y = 7; let mut s = 0; for i in 0..5_000_000i64 { x = i; s += x + y; } s }
        "hof" => {
            let values: Vec<i64> = (0..500_000i64).collect();
            let mapped: Vec<i64> = values.iter().map(|&x| x * 2).collect();
            let filtered: Vec<i64> = mapped.into_iter().filter(|&x| x > 500_000).collect();
            filtered.iter().sum()
        }
        "startup" => { println!("READY"); return; }
        _ => panic!("unknown workload"),
    };
    println!("RESULT|{workload}|{checksum}");
}
