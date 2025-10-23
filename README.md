# rust_wc

**Build the project in release mode:**
```bash
    cargo build --release   # or: cargo build -r
```

**Usage:**
```bash
    target/release/rust_wc [-cmlLw] [file_path]
```

*If file_path is omitted or replaced with -, the program reads from standard input.*

**Options:**

|Option|Usage|
|--|--|
| -c | Count bytes in the file. |
| -m | Count characters in the file. |
| -l | Count lines in the file. |
| -L | Find the length of the longest line in the file. |
| -w | Count words in the file. |

*Note: Only short options are currently supported. Long options may be added later.*

**Default behavior:**

If no options are supplied, rust_wc behaves like the traditional wc utility: it outputs the line, word, and byte counts.

⚠️ ***This project has been created for learning purposes and is in no way intended to be a replacement for GNU coreutils version of wc*** ⚠️
