use std::time::Instant;
use ascent::ascent;
use std::fs;
use std::collections::HashMap;

struct Interner {
    map: HashMap<String, u32>,
    inverse: Vec<String>,
}

impl Interner {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            inverse: Vec::new(),
        }
    }

   
    fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.map.get(s) {
            return id;
        }
        let id = self.inverse.len() as u32;
        self.map.insert(s.to_string(), id);
        self.inverse.push(s.to_string());
        id
    }


    fn lookup(&self, id: u32) -> &str {
        &self.inverse[id as usize]
    }
}



ascent! {
pub struct FamilyProgram;

relation parent(u32, u32);
relation male(u32);
relation female(u32);
relation spouse(u32, u32);

relation married(u32, u32);
married(x, y) <-- spouse(x, y);
married(y, x) <-- spouse(x, y);

relation grandparent(u32, u32);
grandparent(x, z) <-- parent(x, y), parent(y, z);

relation ancestor(u32, u32);
ancestor(x, y) <-- parent(x, y);
ancestor(x, z) <-- parent(x, y), ancestor(y, z);

relation sibling(u32, u32);
sibling(x, y) <-- parent(p, x), parent(p, y), if x != y;

relation uncle(u32, u32);
uncle(u, x) <-- parent(p, x), sibling(u, p), male(u);

relation aunt(u32, u32);
aunt(a, x) <-- parent(p, x), sibling(a, p), female(a);

relation cousin(u32, u32);
cousin(x, y) <--
    parent(px, x), parent(py, y),
    sibling(px, py),
    if x != y;

relation descendant(u32, u32);
descendant(y, x) <-- parent(x, y);
descendant(z, x) <-- parent(x, y), descendant(z, y);

relation parent_in_law(u32, u32);
parent_in_law(x, y) <-- married(y, s), parent(x, s);

relation brother_in_law(u32, u32);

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

fn load_2col(path: &str, interner: &mut Interner) -> Vec<(u32, u32)> {
    match std::fs::read_to_string(path) {
        Ok(content) => content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let mut it = l.split('\t');

                let a = it
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"');

                let b = it
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"');

                let a_id = interner.intern(a);
                let b_id = interner.intern(b);

                (a_id, b_id)
            })
            .collect(),
        Err(_) => {
            println!("Warning can't find {}", path);
            vec![]
        }
    }
}

fn load_1col(path: &str, interner: &mut Interner) -> Vec<(u32,)> {
    match std::fs::read_to_string(path) {
        Ok(content) => content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let a = l
                    .trim()
                    .trim_matches('"');

                let a_id = interner.intern(a);

                (a_id,)
            })
            .collect(),
        Err(_) => {
            println!("Warning can't find {}", path);
            vec![]
        }
    }
}



fn main() {
    let mut interner = Interner::new();

    let mut prog = FamilyProgram::default();

    prog.parent = load_2col("facts/parent.facts", &mut interner);
    prog.spouse = load_2col("facts/spouse.facts", &mut interner);
    prog.male   = load_1col("facts/male.facts", &mut interner);
    prog.female = load_1col("facts/female.facts", &mut interner);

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
        println!(
            "  {} is an ancestor of {}",
            interner.lookup(*a),
            interner.lookup(*b)
        );
    }
}