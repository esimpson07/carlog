mod models;
mod storage;

use std::error::Error;
use std::path::Path;

use chrono::{Local, Months, NaiveDate};
use clap::{Parser, Subcommand};

use models::{MaintenanceInterval, ServiceRecord};

// default numbers for "due soon" (500 miles or 30 days)
const DUE_SOON_MILES: i64 = 500;
const DUE_SOON_DAYS: i64 = 30;

/// carlog is a program that logs maintenance work on cars
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// adds one log, with specified vehicle, service, mileage, date, and/or note
    Add {
        /// a vehicle is a car name or model, like 2026 Toyota Camry
        #[arg(long, value_parser = parse_name)]
        vehicle: String,

        /// a service is some kind of maintenance performed, like Oil Change
        #[arg(long, value_parser = parse_name)]
        service: String,

        /// a mileage log logs the odometer reading, like 32000
        #[arg(long)]
        miles: u32,

        /// a date is the day the service was performed, like 2026-11-29
        #[arg(long)]
        date: Option<NaiveDate>,

        /// a note is any text to go with a service record, like Example Notes
        #[arg(long)]
        notes: Option<String>,
    },

    /// lists service records
    List {
        /// filters listing criteria to info tied to a vehicle
        #[arg(long, value_parser = parse_name)]
        vehicle: Option<String>,

        /// filters listing criteria to info tied to a service
        #[arg(long, value_parser = parse_name)]
        service: Option<String>,
    },

    /// removes a saved record by id
    Remove {
        /// the id of a record, found using list
        id: u32,
    },

    /// sets the interval for maintenance
    Interval {
        /// selects the vehicle this applies to
        #[arg(long, value_parser = parse_name)]
        vehicle: String,

        /// selects the type of service
        #[arg(long, value_parser = parse_name)]
        service: String,

        // ensures all values are 1 or greater, to avoid 0 or negative repeats
        /// repeats every N miles
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        every_miles: Option<u32>,

        /// repeats every N months
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        every_months: Option<u32>,
    },

    /// reports what is coming up
    Due {
        /// the current mileage
        #[arg(long)]
        miles: u32,

        /// the vehicle in question
        #[arg(long, value_parser = parse_name)]
        vehicle: String,
    },
}

// main() calls run() to print any errors and exit with code 1
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

/// run() is responsible for the CLI interface, matching commands to their behaviors
fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let path = Path::new(storage::DATA_FILE);
    let mut data = storage::load(path)?;

    match cli.command {
        Commands::Add {
            vehicle,
            service,
            miles,
            date,
            notes,
        } => {
            // gets the largest id from the data and then adds 1 to get the new id so they never repeat after a remove
            let id = data.records.iter().map(|r| r.id).max().unwrap_or(0) + 1;
            // date gets set to the specified date or the current, if none is specified
            let today = Local::now().date_naive();
            let date = date.unwrap_or(today);
            // rejects future dates
            if date > today {
                return Err(format!("--date {date} is in the future (today is {today})").into());
            }

            let record = ServiceRecord {
                id,
                vehicle,
                service,
                date,
                miles,
                notes,
            };
            // prints out the confirmation of the record that was added, including id, service, vehicle, miles, and date
            println!(
                "Added record #{}: {} on {} at {} mi, {}",
                record.id, record.service, record.vehicle, record.miles, record.date
            );
            // pushes the record and saves the data to the path
            data.records.push(record);
            storage::save(path, &data)?;
        }
        Commands::List { vehicle, service } => {
            // .iter() walks through all the records, but each .filter() keeps only the records
            // where its closure returns true, and .collect() keeps the true-returning ones into a Vec
            let mut records: Vec<&ServiceRecord> = data
                .records
                .iter()
                .filter(|r| {
                    vehicle
                        .as_ref()
                        .is_none_or(|v| r.vehicle.eq_ignore_ascii_case(v))
                })
                .filter(|r| {
                    service
                        .as_ref()
                        .is_none_or(|s| r.service.eq_ignore_ascii_case(s))
                })
                .collect();

            // check if there are any records, then print
            if records.is_empty() {
                println!("No records found.");
                return Ok(());
            }

            // sorts by oldest dates first. Key is a tuple (date, id), so dates get compared first then ids
            records.sort_by_key(|r| (r.date, r.id));

            // pads all with different values (id with at least 4 characters, date with at least 10)
            // so all the columns line up
            println!(
                "{:<4} {:<10} {:<15} {:<20} {:>9}  NOTES",
                "ID", "DATE", "VEHICLE", "SERVICE", "MILES"
            );
            for r in records {
                println!(
                    "{:<4} {:<10} {:<15} {:<20} {:>9}  {}",
                    r.id,
                    r.date,
                    r.vehicle,
                    r.service,
                    r.miles,
                    // notes is Option<String>, and as_deref borrows so it doesn't move
                    r.notes.as_deref().unwrap_or("")
                );
            }
        }
        Commands::Remove { id } => {
            // finds the record of the index, and if it doesn't find one then returns Err
            let Some(index) = data.records.iter().position(|r| r.id == id) else {
                // returns the error
                return Err(format!("no record with id {id}").into());
            };

            // removes the specified index's record
            let removed = data.records.remove(index);
            // saves to the storage before printing removed, in case of failure
            storage::save(path, &data)?;

            println!(
                "Removed record #{}: {} on {} at {} mi, {}",
                removed.id, removed.service, removed.vehicle, removed.miles, removed.date
            );
        }
        Commands::Interval {
            vehicle,
            service,
            every_miles,
            every_months,
        } => {
            // ensures that an interval has at least repeat miles or repeat months
            if every_miles.is_none() && every_months.is_none() {
                return Err("give --every-miles, --every-months, or both".into());
            }
            let rule = describe_interval(every_miles, every_months);

            // iterates through mutable data intervals to check if it exists, then update
            let existing = data.intervals.iter_mut().find(|i| {
                i.vehicle.eq_ignore_ascii_case(&vehicle) && i.service.eq_ignore_ascii_case(&service)
            });
            match existing {
                Some(interval) => {
                    interval.every_miles = every_miles;
                    interval.every_months = every_months;
                    println!("Updated interval: {service} on {vehicle} {rule}");
                }
                None => {
                    println!("Set interval: {service} on {vehicle} {rule}");
                    data.intervals.push(MaintenanceInterval {
                        vehicle,
                        service,
                        every_miles,
                        every_months,
                    });
                }
            }
            storage::save(path, &data)?;
        }
        Commands::Due { miles, vehicle } => {
            let today = Local::now().date_naive();

            // miles must be higher than the highest logged mileage
            let highest = data
                .records
                .iter()
                .filter(|r| r.vehicle.eq_ignore_ascii_case(&vehicle))
                .map(|r| r.miles)
                .max()
                .unwrap_or(0);
            if miles < highest {
                return Err(format!(
                    "--miles {miles} is lower than the highest logged mileage for {vehicle} ({highest} mi)"
                )
                .into());
            }
            let intervals: Vec<&MaintenanceInterval> = data
                .intervals
                .iter()
                .filter(|i| i.vehicle.eq_ignore_ascii_case(&vehicle))
                .collect();

            if intervals.is_empty() {
                println!("No intervals set for {vehicle}. Add one with `carlog interval`.");
                return Ok(());
            }

            println!("{vehicle} at {miles} mi, {today}:");
            for interval in intervals {
                // last iterates through the data records and filters for ones with
                // equal vehicle and service strings (ignoring case)
                let last = data
                    .records
                    .iter()
                    .filter(|r| {
                        r.vehicle.eq_ignore_ascii_case(&interval.vehicle)
                            && r.service.eq_ignore_ascii_case(&interval.service)
                    })
                    .max_by_key(|r| (r.date, r.id));

                // if last is not Some, then prints never logged service
                let Some(last) = last else {
                    println!("  {:<9} {:<20} never logged", "DUE", interval.service);
                    continue;
                };

                let mut status = Status::Ok;
                let mut parts = Vec::new();

                if let Some(every) = interval.every_miles {
                    // convert to i64 to allow negatives, letting overdue work properly
                    let due_at = i64::from(last.miles) + i64::from(every);
                    let left = due_at - i64::from(miles);
                    // turns miles left into a status, and .max() keeps the worse of it and the current status
                    status = status.max(Status::from_left(left, DUE_SOON_MILES));
                    parts.push(format!("{due_at} mi ({})", left_text(left, "mi")));
                }

                if let Some(every) = interval.every_months {
                    // due date = last service date + N months (checked_ returns None instead of crashing on overflow)
                    let due_on = last
                        .date
                        .checked_add_months(Months::new(every))
                        .ok_or("due date is out of range")?;
                    let left = (due_on - today).num_days();
                    status = status.max(Status::from_left(left, DUE_SOON_DAYS));
                    parts.push(format!("{due_on} ({})", left_text(left, "days")));
                }

                println!(
                    "  {:<9} {:<20} last {} @ {} mi; due {}",
                    status.label(),
                    interval.service,
                    last.date,
                    last.miles,
                    parts.join(" or ")
                );
            }
        }
    }

    Ok(())
}

// Status is an enum
// PartialOrd lets status comparisons happen using operators
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Ok,
    DueSoon,
    Overdue,
}

impl Status {
    /// decides the status based on distance left and distance qualifying as "soon"
    fn from_left(left: i64, soon: i64) -> Status {
        if left < 0 {
            Status::Overdue
        } else if left <= soon {
            Status::DueSoon
        } else {
            Status::Ok
        }
    }

    /// sets label for status reports
    fn label(self) -> &'static str {
        match self {
            Status::Ok => "OK",
            Status::DueSoon => "DUE SOON",
            Status::Overdue => "OVERDUE",
        }
    }
}

/// checks if name is a string and trims whitespace off of it, returns Err if empty
fn parse_name(s: &str) -> Result<String, String> {
    let name = s.trim();
    if name.is_empty() {
        return Err("can't be empty".to_string());
    }
    Ok(name.to_string())
}

/// builds the string describing every N miles, N months, or both
fn describe_interval(every_miles: Option<u32>, every_months: Option<u32>) -> String {
    match (every_miles, every_months) {
        (Some(m), Some(mo)) => format!("every {m} mi or {mo} months"),
        (Some(m), None) => format!("every {m} mi"),
        (None, Some(mo)) => format!("every {mo} months"),
        (None, None) => String::new(),
    }
}

/// number of miles left, if negative then over
fn left_text(left: i64, unit: &str) -> String {
    if left < 0 {
        format!("{} {unit} over", -left)
    } else {
        format!("{left} {unit} left")
    }
}
