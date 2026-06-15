use std::collections::HashMap;
use std::fs;
use std::time::Instant;

use ascent::ascent_par;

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

ascent_par! {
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

fn load_2col(path: &str, interner: &mut Interner) -> ascent::boxcar::Vec<(u32, u32)> {
    let out = ascent::boxcar::Vec::new();

    match fs::read_to_string(path) {
        Ok(content) => {
            for line in content.lines().filter(|l| !l.trim().is_empty()) {
                let mut it = line.split('\t');

                let a = it.next().unwrap_or("").trim().trim_matches('"');
                let b = it.next().unwrap_or("").trim().trim_matches('"');

                let a_id = interner.intern(a);
                let b_id = interner.intern(b);

                out.push((a_id, b_id));
            }
        }
        Err(_) => {
            println!("Warning can't find {}", path);
        }
    }

    out
}

fn load_1col(path: &str, interner: &mut Interner) -> ascent::boxcar::Vec<(u32,)> {
    let out = ascent::boxcar::Vec::new();

    match fs::read_to_string(path) {
        Ok(content) => {
            for line in content.lines().filter(|l| !l.trim().is_empty()) {
                let a = line.trim().trim_matches('"');
                let a_id = interner.intern(a);

                out.push((a_id,));
            }
        }
        Err(_) => {
            println!("Warning can't find {}", path);
        }
    }

    out
}

/// Get the actual physical memory used by the current process (in MB).
fn get_memory_usage_mb() -> f64 {
    if let Ok(statm) = fs::read_to_string("/proc/self/statm") {
        let fields: Vec<&str> = statm.split_whitespace().collect();
        if fields.len() > 1 {
            if let Ok(pages) = fields[1].parse::<u64>() {
                return (pages * 4) as f64 / 1024.0;
            }
        }
    }
    0.0
}

fn main() {
    let mut interner = Interner::new();

    let mut prog = FamilyProgram::default();
    prog.parent = load_2col("facts/parent.facts", &mut interner);
    prog.spouse = load_2col("facts/spouse.facts", &mut interner);
    prog.male = load_1col("facts/male.facts", &mut interner);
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
