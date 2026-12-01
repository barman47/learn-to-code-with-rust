use std::ops::Sub;

use chrono::{TimeDelta, prelude::*};

#[derive(Debug)]
struct ValidEvent {
    date: String,
    description: String,
}

fn main() {
    let event_data = vec![
        (
            "2025**04**19 !! 16:00:00 -04:00",
            "Started Rust study session",
        ),
        ("2025**04**20 !! 08:05:30 -04:00", "Made breakfast"),
        ("ERR", "ERR"),
        ("2025**04**22 !! 22:10:45 -04:00", "Went to bed"),
        ("ERR", "ERR"),
        ("2025**04**25 !! 09:00:03 -04:00", "Resumed Rust study"),
    ];

    let mut valid_event_data: Vec<ValidEvent> = Vec::new();

    for event in event_data.into_iter() {
        let (timestamp, description) = event;
        if timestamp != "ERR" || description != "ERR" {
            valid_event_data.push(ValidEvent {
                date: timestamp.to_string(),
                description: description.to_string(),
            })
        }
    }

    for (index, valid_event) in valid_event_data.into_iter().enumerate() {
        let timestamp = valid_event.date.split(" ").collect::<Vec<&str>>();
        let date = timestamp[0];
        let time = timestamp[2];
        let offset = timestamp[3];

        let date = DateTime::parse_from_str(
            &format!("{} {} {}", date, time, offset),
            "%Y**%m**%d %H:%M:%S %z",
        )
        .unwrap();

        println!("Event time: {}", date.format("%Y-%m-%d %H:%M:%S"));
        println!("Event message: {}", valid_event.description);
        // if index > 0 {
        //     let hours_difference = println!(
        //         "Time since previous event {}h {}m {}s ",
        //         TimeDelta::hours(date.hour() - TimeDelta::hours(hours))
        //     );
        // }
        println!("");
    }
}
