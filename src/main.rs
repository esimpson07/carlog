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
            println!("[list] vehicle={vehicle:?} service={service:?}");
        }
        Commands::Remove { id } => {
            println!("[remove] id={id}");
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
