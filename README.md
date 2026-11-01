# carlog

A Rust CLI tool intended to log car maintenance history and to track what service is due.

## Project Goal

I currently keep track of all of my car's maintenance history mentally or randomly written down, so I often forget what I have done or when I have done it. This program logs every service by vehicle, date, and mileage, and can tell me what I need to pay attention to next based on the mileage intervals that I set.

## MVP Scope

- add: adds a service record (vehicle, date, mileage, service type, additional notes)
- list: shows the service history for a vehicle sorted by date
- remove: removes a service record by ID
- interval: sets the mileage interval for specific services
- due: show upcoming and overdue services for the specified mileage
All the records are saved in a JSON file locally.

## Future plans

- Cost-tracking for maintenance
- Total time spent working
- CSV exports

## Tech stack

- Language: Rust
- CLI parsing: Clap CLI
- JSON records: serde_json
- Date parsing: chrono
- Version control: GitHub

## Design

### System Diagram

![System Diagram](docs/system-diagram.drawio.png)

### Eisenhower Matrix

[Eisenhower Matrix (PDF)](docs/eisenhower-matrix.pdf)

## Usage

Requires Rust (Preferably 1.92.0 or higher)

```
git clone https://github.com/esimpson07/carlog.git
cd carlog
cargo build
cargo run -- <cmd>
```

More usage command examples will be added as features are officially added.
