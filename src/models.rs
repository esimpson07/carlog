use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// a ServiceRecord stores all possible flags from a service
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ServiceRecord {
    /// record id for easy access deletion
    pub id: u32,

    /// vehicle name
    pub vehicle: String,

    /// service type
    pub service: String,

    /// date as a NaiveDate, not String
    pub date: NaiveDate,

    /// miles as an unsigned 32-bit int
    pub miles: u32,

    /// notes as an Option<String> because it can be left out
    pub notes: Option<String>,
}

/// a MaintenanceInterval is a recurring interval
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaintenanceInterval {
    /// chooses the vehicle this applies to
    pub vehicle: String,

    /// what kind of service is it
    pub service: String,

    /// how many miles does it repeat? This is optional
    pub every_miles: Option<u32>,

    /// how many months does it repeat? This is optional
    pub every_months: Option<u32>,
}

/// Data holds vector lists of ServiceRecords and MaintenanceIntervals,
/// and gets serialized and deserialized for storage
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Data {
    /// lists of ServiceRecords
    pub records: Vec<ServiceRecord>,

    /// lists of Intervals
    pub intervals: Vec<MaintenanceInterval>,
}
