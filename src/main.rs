use std::fs;

#[derive(Clone, Copy)]
struct Option {
    count: usize,
    active: bool,
}

struct Options {
    line: Option,
    longest_line: Option,
    word: Option,
    byte: Option,
    char: Option,
}

fn main() {
    let mut filename = String::new();
    let mut opts = Options {
        line: Option {
            count: 0,
            active: false,
        },
        longest_line: Option {
            count: 0,
            active: false,
        },
        word: Option {
            count: 0,
            active: false,
        },
        byte: Option {
            count: 0,
            active: false,
        },
        char: Option {
            count: 0,
            active: false,
        },
    };

    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg.chars().skip(1) {
                match ch {
                    'l' => opts.line.active = true,
                    'L' => opts.longest_line.active = true,
                    'w' => opts.word.active = true,
                    'c' => opts.byte.active = true,
                    'm' => opts.char.active = true,
                    _ => {
                        eprintln!("Unknown option: -{}", ch);
                        std::process::exit(1);
                    }
                }
            }
        } else if arg == "-" {
            filename = "/dev/stdin".to_string();
        } else {
            filename = arg;
        }
    }
    if filename.is_empty() {
        filename = "/dev/stdin".to_string();
    }

    let content = fs::read_to_string(&filename).expect("Failed to read file");
    opts.line.count = content.bytes().filter(|&b| b == b'\n').count();
    opts.longest_line.count = content.lines().map(|line| line.len()).max().unwrap_or(0);
    opts.word.count = content.split_whitespace().count();
    opts.byte.count = content.len();
    opts.char.count = content.chars().count();
    let active_opts = [opts.line, opts.longest_line ,opts.word, opts.byte, opts.char]
        .iter()
        .filter(|o| o.active)
        .count();

    if active_opts == 0 {
        opts.line.active = true;
        opts.word.active = true;
        opts.byte.active = true;
    }

    let nums: Vec<usize> = [opts.line, opts.longest_line ,opts.word, opts.byte, opts.char]
        .iter()
        .filter(|&o| o.active)
        .map(|o| o.count)
        .collect();

    let alignement = if filename == "/dev/stdin" && active_opts != 1 {
        7
    } else {
        nums.iter().map(|&n| n.to_string().len()).max().unwrap_or(0)
    };
    let formatted: Vec<String> = nums
        .iter()
        .map(|n| format!("{:>width$}", n, width = alignement))
        .collect();

    print!("{}", formatted.join(" "));
    if filename != "/dev/stdin" {
        print!(" {}", filename);
    }
    println!();
}
