use clap::{Parser, Subcommand};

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

        /// a date is the day the service was performed, like 11/29/2026
        #[arg(long)]
        date: Option<String>,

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

    /// sets a fixed criteria that a specific, non-recurring service is due
    Due {
        /// the miles that the service is due at, like 50000
        #[arg(long)]
        miles: u32,

        /// the date the service is due, like 11/29/2026
        #[arg(long)]
        date: Option<String>,

        /// the vehicle the service applies to
        #[arg(long)]
        vehicle: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add {
            vehicle,
            service,
            miles,
            date,
            notes,
        } => {
            println!(
                "[add] vehicle={vehicle} service={service} miles={miles} date={date:?} notes={notes:?}"
            );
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
        Commands::Due {
            miles,
            date,
            vehicle,
        } => {
            println!("[due] miles={miles} date={date:?} vehicle={vehicle:?}");
        }
    }
}
