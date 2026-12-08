use std::{sync::{Arc, Mutex, Barrier}, thread, time::Instant};

fn buy(seats: &Mutex<u32>, qty: u32) -> (&'static str, u32) {
    let mut left = seats.lock().unwrap();
    if !(1..=4).contains(&qty) { return ("invalid quantity", 0); }
    if *left == 0 { return ("sold out", 0); }
    if qty > *left { return ("not enough seats", 0); }
    *left -= qty;
    ("confirmed", qty)
}

fn rush(capacity: u32, quantities: &[u32], detail: bool) -> (usize, u32, f64) {
    assert!(capacity > 0);
    let seats = Arc::new(Mutex::new(capacity));
    let workers = 16.min(quantities.len());
    let gate = Arc::new(Barrier::new(workers + 1));
    let start = Instant::now();
    let handles: Vec<_> = (0..workers).map(|w| {
        let seats = Arc::clone(&seats);
        let gate = Arc::clone(&gate);
        let jobs: Vec<_> = quantities.iter().copied().enumerate().skip(w).step_by(workers).collect();
        thread::spawn(move || {
            gate.wait();
            jobs.into_iter().map(|(id, qty)| {
                let (status, sold) = buy(&seats, qty);
                assert!(sold == 0 || sold == qty);
                (id, qty, status, sold)
            }).collect::<Vec<_>>()
        })
    }).collect();
    gate.wait();
    let mut outcomes: Vec<_> = handles.into_iter().flat_map(|h| h.join().unwrap()).collect();
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let remaining = *seats.lock().unwrap();
    let sold: u32 = outcomes.iter().map(|r| r.3).sum();
    let confirmed = outcomes.iter().filter(|r| r.2 == "confirmed").count();
    assert_eq!(outcomes.len(), quantities.len());
    assert_eq!(sold + remaining, capacity);
    assert!(remaining <= capacity);
    if detail {
        outcomes.sort_by_key(|r| r.0);
        for (id, qty, status, sold) in outcomes { println!("Customer {id}: requested {qty}, {status}, sold {sold}"); }
    }
    (confirmed, remaining, ms)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "correctness".to_string());
    if mode == "correctness" {
        let seats = Mutex::new(10);
        let expected = [("confirmed",6),("confirmed",2),("not enough seats",2),("confirmed",0),("sold out",0),("invalid quantity",0),("invalid quantity",0)];
        for (i, qty) in [4,4,3,2,1,0,5].iter().copied().enumerate() {
            let (status, sold) = buy(&seats, qty);
            let left = *seats.lock().unwrap();
            assert_eq!((status,left), expected[i]);
            println!("{}: qty={qty}, {status}, sold={sold}, remaining={left}", (b'A'+i as u8) as char);
        }
        for (cap,n,qty,expected) in [(100,1000,1,100),(50,200,2,25)] {
            let mut times = Vec::new();
            for _ in 0..100 {
                let (c,r,ms) = rush(cap,&vec![qty;n],false);
                assert_eq!((c,r),(expected,0)); times.push(ms);
            }
            println!("capacity={cap}, requests={n}, qty={qty}: 100/100 passed; confirmed={expected}, rejected={}, remaining=0, mean_ms={:.3}",n-expected,times.iter().sum::<f64>()/100.0);
        }
        let mixed: Vec<u32> = (0..200).map(|i| i%4+1).collect();
        for _ in 0..100 { rush(53,&mixed,false); }
        println!("Mixed quantities: 100/100 invariant checks passed");
        let (c,r,ms) = rush(10,&[4,4,3,2,1,0,5],true);
        println!("Mixed demo: confirmed={c}, rejected={}, remaining={r}, ms={ms:.3}",7-c);
    } else if mode == "performance" {
        for n in [100,1000,5000,10000] {
            let mut times = Vec::new();
            for _ in 0..10 {
                let (c,r,ms) = rush(100,&vec![1;n],false);
                assert_eq!((c,r),(100,0)); times.push(ms);
            }
            times.sort_by(|a,b| a.partial_cmp(b).unwrap());
            println!("requests={n}, confirmed=100, rejected={}, remaining=0, 10/10 passed, median_ms={:.3}, min_ms={:.3}, max_ms={:.3}",n-100,(times[4]+times[5])/2.0,times[0],times[9]);
        }
    } else { panic!("Use correctness or performance"); }
}
