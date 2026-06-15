use std::time::Instant;
use ascent::ascent_par;
use std::fs;

ascent_par! {
pub struct FamilyProgram;


relation parent(String, String);
relation male(String);
relation female(String);
relation spouse(String, String);


relation married(String, String);
married(x, y) <-- spouse(x, y);
married(y, x) <-- spouse(x, y);


relation grandparent(String, String);
grandparent(x, z) <-- parent(x, y), parent(y, z);

relation ancestor(String, String);
ancestor(x, y) <-- parent(x, y);
ancestor(x, z) <-- parent(x, y), ancestor(y, z);

relation sibling(String, String);
sibling(x, y) <-- parent(p, x), parent(p, y), if x != y;

relation uncle(String, String);
uncle(u, x) <-- parent(p, x), sibling(u, p), male(u);

relation aunt(String, String);
aunt(a, x) <-- parent(p, x), sibling(a, p), female(a);

relation cousin(String, String);
cousin(x, y) <--
    parent(px, x), parent(py, y),
    sibling(px, py),
    if x != y;

relation descendant(String, String);
descendant(y, x) <-- parent(x, y);
descendant(z, x) <-- parent(x, y), descendant(z, y);

relation parent_in_law(String, String);
parent_in_law(x, y) <-- married(y, s), parent(x, s);

relation brother_in_law(String, String);

brother_in_law(x, y) <--
    married(x, wife),
    female(wife),
    sibling(wife, sister),
    female(sister),
    married(sister, y),
    male(x),
    male(y),
    if x != y;

}

fn load_2col(path: &str) -> ascent::boxcar::Vec<(String, String)> {
    let out = ascent::boxcar::Vec::new();

    match std::fs::read_to_string(path) {
        Ok(content) => {
            for line in content.lines().filter(|l| !l.trim().is_empty()) {
                let mut it = line.split('\t');

                let a = it
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .to_string();

                let b = it
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .to_string();

                out.push((a, b));
            }
        }
        Err(_) => {
            println!("Warning can't find {}", path);
        }
    }

    out
}

fn load_1col(path: &str) -> ascent::boxcar::Vec<(String,)> {
    let out = ascent::boxcar::Vec::new();

    match std::fs::read_to_string(path) {
        Ok(content) => {
            for line in content.lines().filter(|l| !l.trim().is_empty()) {
                let a = line.trim().trim_matches('"').to_string();
                out.push((a,));
            }
        }
        Err(_) => {
            println!("Warning can't find {}", path);
        }
    }

    out
}



/// Get the actual physical memory used by the current process (in MB)
fn get_memory_usage_mb() -> f64 {
    // Read the process memory status virtual file on Linux
    if let Ok(statm) = fs::read_to_string("/proc/self/statm") {
        let fields: Vec<&str> = statm.split_whitespace().collect();
        if fields.len() > 1 {
            // fields[1] represents the Resident Set Size (RSS) in pages
            if let Ok(pages) = fields[1].parse::<u64>() {
                // Linux default page size is typically 4KB (4096 bytes)
                // pages * 4 = KB, divided by 1024 = MB
                return (pages * 4) as f64 / 1024.0;
            }
        }
    }
    0.0
}

/*
fn bench_polonius_naive(clap_dir: &str, bench_name: &str) {
    // 1. Load facts data...
    
    let mem_before = get_memory_usage_mb();
    let before = Instant::now();
    
    // 2. Run the core inference engine
    prog.run(); 
    
    let elapsed = before.elapsed();
    let mem_after = get_memory_usage_mb();
    // 3. Print data ready to paste into your Notion/Excel table
    println!("\n=== Experiment Results ===");
    println!("Rule inference time: {:.3}s", elapsed.as_secs_f64());
    println!("Physical memory before inference: {:.2} MB", mem_before);
    println!("Physical memory after inference: {:.2} MB", mem_after);
    println!("Net memory overhead (Delta): {:.2} MB", mem_after - mem_before);
}
*/


fn main() {
    let mut prog = FamilyProgram::default();
    prog.parent = load_2col("facts/parent.facts");
    prog.spouse = load_2col("facts/spouse.facts");
    prog.male   = load_1col("facts/male.facts");
    prog.female = load_1col("facts/female.facts");

    // ✅ mem_before must be captured BEFORE prog.run()
    let mem_before = get_memory_usage_mb();
    let start = Instant::now();

    prog.run();

    let elapsed = start.elapsed();
    let mem_after = get_memory_usage_mb();

    println!("\n=== Experiment Results ===");
    println!("Rule inference time:              {:.3}s", elapsed.as_secs_f64());
    println!("Physical memory before inference: {:.2} MB", mem_before);
    println!("Physical memory after inference:  {:.2} MB", mem_after);
    println!("Net memory overhead (Delta):      {:.2} MB", mem_after - mem_before);

    println!("grandparent:    {} pairs", prog.grandparent.len());
    println!("ancestor:       {} pairs", prog.ancestor.len());
    println!("sibling:        {} pairs", prog.sibling.len());
    println!("uncle:          {} pairs", prog.uncle.len());
    println!("aunt:           {} pairs", prog.aunt.len());
    println!("cousin:         {} pairs", prog.cousin.len());
    println!("descendant:     {} pairs", prog.descendant.len());
    println!("parent_in_law:  {} pairs", prog.parent_in_law.len());
    println!("brother_in_law: {} pairs", prog.brother_in_law.len());

    println!("\n=== Top 5 ancestor relationships ===");
    for (a, b) in prog.ancestor.iter().take(5) {
    println!("  {} is an ancestor of {}", a, b);
}
}