use std::fs;
use std::io::Write;

fn parse_csv_line(line: &str) -> Vec<&str> {
let mut fields = vec![];
let mut start = 0;
let mut in_quotes = false;
let bytes = line.as_bytes();


for i in 0..bytes.len() {
    match bytes[i] {
        b'"' => in_quotes = !in_quotes,
        b',' if !in_quotes => {
            fields.push(&line[start..i]);
            start = i + 1;
        }
        _ => {}
    }
}
fields.push(&line[start..]);
fields
}

fn clean_field(s: &str) -> String {
s.trim()
.trim_matches('"')
.split('/')
.last()
.unwrap_or("")
.to_string()
}

fn convert_single(input: &str, output: &str) {
let content = fs::read_to_string(input)
.unwrap_or_else(|e| panic!("读取失败 {}: {}", input, e));
let mut lines = content.lines();
lines.next();
let mut output_file = fs::File::create(output)
.unwrap_or_else(|e| panic!("创建文件失败 {}: {}", output, e));
let mut count = 0;
for line in lines {
if line.trim().is_empty() { continue; }
let fields = parse_csv_line(line);
let person = clean_field(fields[0]);
if person.is_empty() { continue; }
writeln!(output_file, "\"{}\"", person).unwrap();
count += 1;
}
println!("转换完成，共 {} 条记录 → {}", count, output);
}

fn main() {
convert_single("raw_data/male.csv",   "facts/male.facts");
convert_single("raw_data/female.csv", "facts/female.facts");
}