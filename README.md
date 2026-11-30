# carlog

A Rust CLI tool that logs car maintenance and tells you about upcoming or overdue services.

## The problem

I currently keep track of all of my car's maintenance history mentally or randomly written down, so I often forget what I have done or when I have done it. This program logs every service by vehicle, date, and mileage, and can tell me what I need to pay attention to next based on the mileage intervals that I set.

## How It Works

carlog is a CLI program that has five distinct commands:

- `add`: adds a service record (vehicle, date, mileage, service type, additional notes)
- `list`: shows the service history for a vehicle sorted by date
- `remove`: removes a record by ID
- `interval`: sets the repeat interval for specific services, either in every N miles, every N months, or both
- `due`: compares the intervals against recent service records and either reports OK, DUE SOON, OVERDUE, or DUE, depending on mileage and day counts
All the records are saved in a JSON file locally.

Each time it runs:

1. **clap** parses the commands into different arguments before any of the code runs
2. The program loads maintenance.json, and if it does not exist then it starts with new data
3. The specified command runs, whether it's `add`, `remove`, or `interval` (which save the data back to maintenance.json) or `list` / `due`, which just read it
4. The result (or error message) then gets printed to the terminal

![System Diagram](docs/system-diagram.drawio.png)

[Eisenhower Matrix (PDF)](docs/eisenhower-matrix.pdf)

## Schedule Feature

For my schedule feature, I added time-based intervals. The MVP tracked intervals based on mileage only, but I added this from the important section of my Eisenhower Matrix

## Tech stack

- Language: Rust 2024 
- CLI parsing: Clap CLI: parses commands and arguments, validates input, and generates `--help`
- JSON records: serde + serde_json: converts records and intervals into JSON for saving and loading
- Date parsing: chrono: stores dates as real Calendar dates, and also adds months for due dates on intervals
- Data storage: maintenance.json: a local JSON file that has all of the service records and intervals. This is in .gitignore so it never gets uploaded to GitHub.
- Version control: GitHub

## Setup

### 1. Install Rust

Install Rust 1.85 or higher from rustup.rs. On Windows, you'll also be asked to install the VS C++ Build Tools. Afterwards, you can check the installation succeeded by running:

```
cargo --version
```

### 2. Clone and build

```
git clone https://github.com/esimpson07/carlog.git
cd carlog
cargo build
```

### 3. Run the code

You can now run the code using `cargo run --` followed by the command:

```
cargo run -- --help
```

### Example

Here in the example, we will log two services, list them, set intervals, and then see what is due:

```
$ cargo run -- add --vehicle camry --service "oil change" --miles 32000 --date 2026-10-01
Added record #1: oil change on camry at 32000 mi, 2026-10-01

$ cargo run -- add --vehicle camry --service "tire rotation" --miles 30500 --date 2026-08-14 --notes "rotated front to back"
Added record #2: tire rotation on camry at 30500 mi, 2026-08-14

$ cargo run -- list
ID   DATE       VEHICLE         SERVICE                  MILES  NOTES
2    2026-08-14 camry           tire rotation            30500  rotated front to back
1    2026-10-01 camry           oil change               32000

$ cargo run -- interval --vehicle camry --service "oil change" --every-miles 5000 --every-months 6
Set interval: oil change on camry every 5000 mi or 6 months

$ cargo run -- interval --vehicle camry --service "tire rotation" --every-miles 7500
Set interval: tire rotation on camry every 7500 mi

$ cargo run -- interval --vehicle camry --service "coolant flush" --every-miles 50000
Set interval: coolant flush on camry every 50000 mi

$ cargo run -- due --vehicle camry --miles 37600
camry at 37600 mi, 2026-11-29:
  OVERDUE   oil change           last 2026-10-01 @ 32000 mi; due 37000 mi (600 mi over) or 2027-04-01 (123 days left)
  DUE SOON  tire rotation        last 2026-08-14 @ 30500 mi; due 38000 mi (400 mi left)
  DUE       coolant flush        never logged

$ cargo run -- remove 2
Removed record #2: tire rotation on camry at 30500 mi, 2026-08-14
```

**Notes:**
- Dates are formatted as YYYY-MM-DD instead of MM-DD-YYYY. Additionally, if you leave out --date, it just uses the current day.
- Names ignore case, so no need to type Camry or Toyota specifically every time.
- `due` needs `--vehicle` and the vehicle's current mileage in `--miles`.
- Running `interval` again on the same vehicle on a specific service replaces the old one with the new one.
- You can run `cargo run -- <command> --help` to see all the options a command has.

## Roadmap

- [x] Set up the GitHub repo and Rust project
- [x] Set up the Clap CLI commands (`add`, `list`, `remove`, `interval`, `due`)
- [x] Define the data models (`ServiceRecord`, `MaintenanceInterval`)
- [x] Add JSON file storage (loading and saving)
- [x] Implement the `add` command
- [x] Implement the `list` command with filter criteria
- [x] Implement the `remove` command with IDs
- [x] Implement the `interval` and `due` commands (mileage intervals)
- [x] **Schedule feature:** time-based intervals (`--every-months`) optional in `interval` and `due`
- [x] Validate input and ensure testing quality (empty names, trailing spaces, name case, future dates, odometer lower than previously logged mileage)
- [x] Write the README
- [ ] Store data in a fixed directory on the PC so carlog works from any location
- [ ] Commands to list and delete intervals
- [ ] Cost tracking for services
- [ ] Total time spent on maintenance
- [ ] CSV exports

## Demo

[Video walkthrough](https://youtu.be/YZdbFoJsq10)