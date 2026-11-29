mod models;
mod storage;

use std::error::Error;
use std::path::Path;

use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand};

use models::ServiceRecord;

/// carlog is a program that logs maintenance work on cars
#[derive(Parser)]
#[command(name = "carlog", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// adds one log, with specified vehicle, service, mileage, date, and/or note
    Add {
        /// a vehicle is a car name or model, like 2026 Toyota Camry
        #[arg(long)]
        vehicle: String,

        /// a service is some kind of maintenance performed, like Oil Change
        #[arg(long)]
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
        #[arg(long)]
        vehicle: Option<String>,

        /// filters listing criteria to info tied to a service
        #[arg(long)]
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
        #[arg(long)]
        vehicle: String,

        /// selects the type of service
        #[arg(long)]
        service: String,

        /// repeats every N miles
        #[arg(long)]
        every_miles: Option<u32>,

        /// repeats every N months
        #[arg(long)]
        every_months: Option<u32>,
    },

    /// reports what is coming up
    Due {
        /// the current mileage
        #[arg(long)]
        miles: u32,

        /// the vehicle in question
        #[arg(long)]
        vehicle: Option<String>,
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
            let date = date.unwrap_or_else(|| Local::now().date_naive());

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
            println!(
                "[interval] vehicle={vehicle} service={service} every_miles={every_miles:?} every_months={every_months:?}"
            );
        }
        Commands::Due { miles, vehicle } => {
            println!("[due] miles={miles} vehicle={vehicle:?}");
        }
    }

    Ok(())
}
