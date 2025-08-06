//! # Laps model
//! This model is used to represent the lap object returned by the Strava API
//! Documentation: https://developers.strava.com/docs/reference/#api-Activities-getLapsByActivityId
use serde::{Deserialize, Serialize};
use crate::models::activities::Athlete;

/// Collection used to retrieve all laps
pub type LapCollection = Vec<Lap>;

// Simple Lap struct
#[derive(Serialize, Deserialize, Debug)]
pub struct Lap {
  pub id: i64,
  pub resource_state: i64,
  pub name: String,
  pub activity: ActivityReference,
  pub athlete: Athlete,
  pub elapsed_time: i64,
  pub moving_time: i64,
  pub start_date: String,
  pub start_date_local: String,
  pub distance: f32,
  pub start_index: i64,
  pub end_index: i64,
  pub total_elevation_gain: f32,
  pub average_speed: f32,
  pub max_speed: f32,
  pub average_cadence: Option<f32>,
  pub device_watts: bool,
  pub average_watts: Option<f32>,
  pub lap_index: i64,
  pub split: i64,
}

// Activity reference.
#[derive(Serialize, Deserialize, Debug)]
pub struct ActivityReference {
  pub id: i64,
  pub resource_state: i64,
}