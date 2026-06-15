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

fn main() {
let content = fs::read_to_string("raw_data/wikidata_family.csv")
.unwrap_or_else(|e| panic!("读取失败: {}", e));


let mut lines = content.lines();
lines.next(); // 跳过header

let mut output = fs::File::create("facts/parent.facts")
	.unwrap_or_else(|e| panic!("创建文件失败: {}", e));

let mut count = 0;
for line in lines {
	if line.trim().is_empty() {
		continue;
	}

	let fields = parse_csv_line(line);
	if fields.len() < 4 {
		continue;
	}

	let parent = clean_field(fields[0]); // 第1列
	let child  = clean_field(fields[2]); // 第3列（跳过parentLabel）

	if parent.is_empty() || child.is_empty() {
		continue;
	}

	writeln!(output, "\"{}\"\t\"{}\"", parent, child).unwrap();
	count += 1;
}

println!("转换完成，共 {} 条记录 → facts/parent.facts", count);


}