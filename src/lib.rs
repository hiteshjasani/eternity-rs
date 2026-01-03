//! Human and bot readable durations
//!
//! Provides human and bot readable formatting of `std::time::Duration`.
//! There are several extension traits to choose from.  Many limit the
//! time period over which they report for conciseness.  But you can also
//! use the [Eternity] trait for general purpose.
//!
//! # Time Periods
//! * [Eternity] - general purpose ranging from milliseconds to days
//! * [MediumEternity] - ranges from seconds to hours
//! * [ShortEternity] - ranges from milliseconds to minutes
//! * [NanoEternity] - ranges from nanoseconds to milliseconds
//!

use std::{
    fmt::{self, Display, Formatter},
    time::Duration,
};

/// Represents time periods ranging from milliseconds to days
pub trait Eternity {
    fn humanize(&self) -> String;
    fn robotize(&self) -> String;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precision {
    Days, Hours, Minutes, Seconds, MilliSeconds, MicroSeconds, NanoSeconds
}

impl From<usize> for Precision {
    fn from(value: usize) -> Self {
        match value {
            0 => Precision::Days,
            1 => Precision::Hours,
            2 => Precision::Minutes,
            3 => Precision::Seconds,
            4 => Precision::MilliSeconds,
            5 => Precision::MicroSeconds,
            6 => Precision::NanoSeconds,
            _ => Precision::Seconds
        }
    }
}

impl From<Precision> for usize {
    fn from(value: Precision) -> Self {
        match value {
            Precision::Days => 0,
            Precision::Hours => 1,
            Precision::Minutes => 2,
            Precision::Seconds => 3,
            Precision::MilliSeconds => 4,
            Precision::MicroSeconds => 5,
            Precision::NanoSeconds => 6,
        }
    }
}

pub fn bounded_precision(least_significant: Precision) -> (Precision, Precision) {
    match least_significant {
        Precision::Days => (Precision::Days, Precision::Days),
        Precision::Hours => (Precision::Days, Precision::Hours),
        _ => {
            let val: usize = least_significant.into();
            return ((val-2).into(), least_significant);
        }
    }
}

pub trait Etern {
    fn humanize(&self, precision: Precision) -> EternHuman;
    fn robotize(&self, precision: Precision) -> EternBot;
}

impl Etern for Duration {
    fn humanize(&self, precision: Precision) -> EternHuman {
        EternHuman { duration: self, precision }
    }

    fn robotize(&self, precision: Precision) -> EternBot {
        EternBot { duration: self, precision }
    }
}

pub struct EternHuman<'a> {
    duration: &'a Duration,
    precision: Precision,
}

pub struct EternBot<'a> {
    duration: &'a Duration,
    precision: Precision,
}

impl Display for EternHuman<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", 1, 2)
    }
}

impl Display for EternBot<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // let (max_p, min_p) = bounded_precision(self.precision);
        // let num_iter: usize = 1_usize + <Precision as Into<usize>>::into(min_p) - <Precision as Into<usize>>::into(max_p);
        // let mut 
        // let big = WHOLE_UNITS.iter()
            // look at std::iter::successors()
            // look at std::iter::fold()
            //   init value - duration
            //   seq - whole_units
            //   accum - output array, cur_idx, remainder
        write!(f, "({}, {})", 3, 4)
    }
}


/// Represents time periods ranging from nanoseconds to milliseconds
pub trait NanoEternity {
    fn humanize(&self) -> String;
    fn robotize(&self) -> String;
}

/// Represents time periods ranging from milliseconds to minutes
pub trait ShortEternity {
    fn humanize(&self) -> String;
    fn robotize(&self) -> String;
}

/// Represents time periods ranging from seconds to hours
pub trait MediumEternity {
    fn humanize(&self) -> String;
    fn robotize(&self) -> String;
}


impl Eternity for Duration {
    fn humanize(&self) -> String {
        to_time_vec(self).into_iter()
            .filter(|x| x.is_ok())
            .map(|x| x.unwrap())
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }

    fn robotize(&self) -> String {
        to_time_vec(self).into_iter()
            .map(unwrap_result)
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }
}

fn to_time_vec(dur: &Duration) -> Vec<Result<String, String>> {
    let units = WHOLE_UNITS;

    let mut accum = dur.as_secs();
    let mut res: Vec<Result<String, String>> = Vec::new();
    for unit in units.iter() {
        let t = accum / unit.interval;
        if t > 0 {
            accum -= t * unit.interval;
            res.push(Ok(format!("{}{}", t, unit.suffix)));
        } else {
            res.push(Err(format!("0{}", unit.suffix)));
        }
    }
    match dur.subsec_millis() {
        0 => res.push(Err("0ms".to_string())),
        _ => res.push(Ok(format!("{}ms", dur.subsec_millis())))
    }

    res
}

impl MediumEternity for Duration {
    fn humanize(&self) -> String {
        to_time_vec_hms(self).into_iter()
            .filter(|x| x.is_ok())
            .map(|x| x.unwrap())
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }

    fn robotize(&self) -> String {
        to_time_vec_hms(self).into_iter()
            .map(unwrap_result)
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }
}

fn to_time_vec(dur: &Duration, least_significant: Precision) -> Vec<Result<String, String>> {
        let mut res: Vec<Result<String, String>> = Vec::new();
        let (most_sig_p, least_sig_p) = bounded_precision(self.precision);
        let num_iter: usize = 1_usize + <Precision as Into<usize>>::into(min_p) - <Precision as Into<usize>>::into(max_p);

        let indexes: (usize, usize) = match (most_sig_p, least_sig_p) {
            (Precision::Days, Precision::Days) => (Precision::Days.into(), Precision::Days.into()),
            (_, _) => (Precision::Hours.into(), Precision::Seconds.into())
        }
        if most_sig_p <=  {
            let big_units = &WHOLE_UNITS[]
        }

        res
}

fn to_time_vec_hms(dur: &Duration) -> Vec<Result<String, String>> {
    let units = &WHOLE_UNITS[1..4];

    let mut accum = dur.as_secs();
    let mut res: Vec<Result<String, String>> = Vec::new();
    for unit in units.iter() {
        let t = accum / unit.interval;
        if t > 0 {
            accum -= t * unit.interval;
            res.push(Ok(format!("{}{}", t, unit.suffix)));
        } else {
            res.push(Err(format!("0{}", unit.suffix)));
        }
    }

    res
}

impl ShortEternity for Duration {
    fn humanize(&self) -> String {
        to_time_vec_msms(self).into_iter()
            .filter(|x| x.is_ok())
            .map(|x| x.unwrap())
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }

    fn robotize(&self) -> String {
        to_time_vec_msms(self).into_iter()
            .map(unwrap_result)
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }
}

fn to_time_vec_msms(dur: &Duration) -> Vec<Result<String, String>> {
    let units = &WHOLE_UNITS[2..4];

    let mut accum = dur.as_secs();
    let mut res: Vec<Result<String, String>> = Vec::new();
    for unit in units.iter() {
        let t = accum / unit.interval;
        if t > 0 {
            accum -= t * unit.interval;
            res.push(Ok(format!("{}{}", t, unit.suffix)));
        } else {
            res.push(Err(format!("0{}", unit.suffix)));
        }
    }
    match dur.subsec_millis() {
        0 => res.push(Err("0ms".to_string())),
        _ => res.push(Ok(format!("{}ms", dur.subsec_millis())))
    }

    res
}

impl NanoEternity for Duration {
    fn humanize(&self) -> String {
        to_time_vec_msusns(self).into_iter()
            .filter(|x| x.is_ok())
            .map(|x| x.unwrap())
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }

    fn robotize(&self) -> String {
        to_time_vec_msusns(self).into_iter()
            .map(unwrap_result)
            .collect::<Vec<String>>()
            .join(" ").to_string()
    }
}

fn to_time_vec_msusns(dur: &Duration) -> Vec<Result<String, String>> {
    let frac_units = FRAC_UNITS;

    let mut accum = dur.subsec_nanos();
    let mut res: Vec<Result<String, String>> = Vec::new();
    for unit in frac_units.iter() {
        let t = accum / unit.interval;
        if t > 0 {
            accum -= t * unit.interval;
            res.push(Ok(format!("{}{}", t, unit.suffix)));
        } else {
            res.push(Err(format!("0{}", unit.suffix)));
        }
    }

    res
}

fn unwrap_result(x: Result<String, String>) -> String {
    match x {
        Ok(x) => x,
        Err(x) => x,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Unit<'a> {
    suffix: &'a str,
    interval: u64,
}

static WHOLE_UNITS: [Unit; 4] = [
    Unit { suffix: "d", interval: (24 * 3600) },
    Unit { suffix: "h", interval: 3600 },
    Unit { suffix: "m", interval: 60 },
    Unit { suffix: "s", interval: 1 },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct FracUnit<'a> {
    suffix: &'a str,
    interval: u32,
}

static FRAC_UNITS: [FracUnit; 3] = [
    FracUnit { suffix: "ms", interval: 1_000_000 },
    FracUnit { suffix: "us", interval: 1_000 },
    FracUnit { suffix: "ns", interval: 1 },
];

#[cfg(test)]
mod tests {
    mod enum_tests {
        use crate::{Precision, bounded_precision};

        #[test]
        fn test_values() {
            assert_eq!(Precision::Days, 0_usize.into());
            assert_eq!(Precision::Hours, 1_usize.into());
            assert_eq!(Precision::Minutes, 2_usize.into());
            assert_eq!(Precision::Seconds, 3_usize.into());
            assert_eq!(Precision::MilliSeconds, 4_usize.into());
            assert_eq!(Precision::MicroSeconds, 5_usize.into());
            assert_eq!(Precision::NanoSeconds, 6_usize.into());
            assert_eq!(Precision::Seconds, 7_usize.into());
            assert_eq!(Precision::Seconds, 100_usize.into());
        }

        #[test]
        fn test_bounds() {
            assert_eq!((Precision::Days, Precision::Days), bounded_precision(Precision::Days));
            assert_eq!((Precision::Days, Precision::Hours), bounded_precision(Precision::Hours));
            assert_eq!((Precision::Days, Precision::Minutes), bounded_precision(Precision::Minutes));
            assert_eq!((Precision::Hours, Precision::Seconds), bounded_precision(Precision::Seconds));
            assert_eq!((Precision::Minutes, Precision::MilliSeconds), bounded_precision(Precision::MilliSeconds));
            assert_eq!((Precision::Seconds, Precision::MicroSeconds), bounded_precision(Precision::MicroSeconds));
            assert_eq!((Precision::MilliSeconds, Precision::NanoSeconds), bounded_precision(Precision::NanoSeconds));
        }
    }

    // mod etern_tests {
    //     use std::time::Duration;
    //     use crate::Etern;

    //     // use super::super::{Etern};

    //     #[test]
    //     fn secs() {
    //         let duration = Duration::from_secs(21);
    //         let exp = "(1, 2)";
    //         assert_eq!(exp, duration.humanize().to_string());
    //     }

    //     #[test]
    //     fn secs_bot() {
    //         let duration = Duration::from_secs(21);
    //         let exp = "(3, 4)";
    //         assert_eq!(exp, duration.robotize().to_string());
    //     }

    //     #[test]
    //     fn secs_format() {
    //         let duration = Duration::from_secs(21);
    //         let exp = "(1, 2)";
    //         assert_eq!(exp, format!("{}", &duration.humanize()));
    //     }

    //     #[test]
    //     fn secs_bot_format() {
    //         let duration = Duration::from_secs(21);
    //         let exp = "(3, 4)";
    //         assert_eq!(exp, format!("{}", &duration.robotize()));
    //     }
    // }


    mod eternity_tests {
        use std::time::Duration;
        use super::super::{Eternity, to_time_vec};

        #[test]
        fn secs() {
            let duration = Duration::from_secs(21);
            let exp = vec![Err("0d".to_string()), Err("0h".to_string()), Err("0m".to_string()), Ok("21s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec(&duration));
        }

        #[test]
        fn secs_human() {
            let duration = Duration::from_secs(21);
            let exp = "21s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn secs_bot() {
            let duration = Duration::from_secs(21);
            let exp = "0d 0h 0m 21s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn mins() {
            let duration = Duration::from_secs(184);
            let exp = vec![Err("0d".to_string()), Err("0h".to_string()), Ok("3m".to_string()), Ok("4s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec(&duration));
        }

        #[test]
        fn mins_human() {
            let duration = Duration::from_secs(184);
            let exp = "3m 4s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn mins_bot() {
            let duration = Duration::from_secs(184);
            let exp = "0d 0h 3m 4s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn hours() {
            let duration = Duration::from_secs(3672);
            let exp = vec![Err("0d".to_string()), Ok("1h".to_string()), Ok("1m".to_string()), Ok("12s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec(&duration));
        }

        #[test]
        fn hours_human() {
            let duration = Duration::from_secs(3672);
            let exp = "1h 1m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn hours_bot() {
            let duration = Duration::from_secs(3672);
            let exp = "0d 1h 1m 12s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn days() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = vec![Ok("1d".to_string()), Ok("1h".to_string()), Ok("1m".to_string()), Ok("12s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec(&duration));
        }

        #[test]
        fn days_human() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "1d 1h 1m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn days_bot() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "1d 1h 1m 12s 0ms";
            assert_eq!(exp, &duration.robotize());
        }
    }

    mod medium_eternity_tests {
        use std::time::Duration;
        use super::super::{MediumEternity, to_time_vec_hms};

        #[test]
        fn secs() {
            let duration = Duration::from_secs(21);
            let exp = vec![Err("0h".to_string()), Err("0m".to_string()), Ok("21s".to_string())];
            assert_eq!(exp, to_time_vec_hms(&duration));
        }

        #[test]
        fn secs_human() {
            let duration = Duration::from_secs(21);
            let exp = "21s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn secs_bot() {
            let duration = Duration::from_secs(21);
            let exp = "0h 0m 21s";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn mins() {
            let duration = Duration::from_secs(184);
            let exp = vec![Err("0h".to_string()), Ok("3m".to_string()), Ok("4s".to_string())];
            assert_eq!(exp, to_time_vec_hms(&duration));
        }

        #[test]
        fn mins_human() {
            let duration = Duration::from_secs(184);
            let exp = "3m 4s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn mins_bot() {
            let duration = Duration::from_secs(184);
            let exp = "0h 3m 4s";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn hours() {
            let duration = Duration::from_secs(3672);
            let exp = vec![Ok("1h".to_string()), Ok("1m".to_string()), Ok("12s".to_string())];
            assert_eq!(exp, to_time_vec_hms(&duration));
        }

        #[test]
        fn hours_human() {
            let duration = Duration::from_secs(3672);
            let exp = "1h 1m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn hours_bot() {
            let duration = Duration::from_secs(3672);
            let exp = "1h 1m 12s";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn days() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = vec![Ok("25h".to_string()), Ok("1m".to_string()), Ok("12s".to_string())];
            assert_eq!(exp, to_time_vec_hms(&duration));
        }

        #[test]
        fn days_human() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "25h 1m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn days_bot() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "25h 1m 12s";
            assert_eq!(exp, &duration.robotize());
        }
    }

    mod short_eternity {
        use std::time::Duration;
        use super::super::{ShortEternity, to_time_vec_msms};

        #[test]
        fn millis() {
            let duration = Duration::from_millis(2134);
            let exp = vec![Err("0m".to_string()), Ok("2s".to_string()), Ok("134ms".to_string())];
            assert_eq!(exp, to_time_vec_msms(&duration));
        }

        #[test]
        fn millis_human() {
            let duration = Duration::from_millis(2134);
            let exp = "2s 134ms";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn millis_bot() {
            let duration = Duration::from_millis(2134);
            let exp = "0m 2s 134ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn secs() {
            let duration = Duration::from_secs(21);
            let exp = vec![Err("0m".to_string()), Ok("21s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec_msms(&duration));
        }

        #[test]
        fn secs_human() {
            let duration = Duration::from_secs(21);
            let exp = "21s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn secs_bot() {
            let duration = Duration::from_secs(21);
            let exp = "0m 21s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn mins() {
            let duration = Duration::from_secs(184);
            let exp = vec![Ok("3m".to_string()), Ok("4s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec_msms(&duration));
        }

        #[test]
        fn mins_human() {
            let duration = Duration::from_secs(184);
            let exp = "3m 4s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn mins_bot() {
            let duration = Duration::from_secs(184);
            let exp = "3m 4s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn hours() {
            let duration = Duration::from_secs(3672);
            let exp = vec![Ok("61m".to_string()), Ok("12s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec_msms(&duration));
        }

        #[test]
        fn hours_human() {
            let duration = Duration::from_secs(3672);
            let exp = "61m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn hours_bot() {
            let duration = Duration::from_secs(3672);
            let exp = "61m 12s 0ms";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn days() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = vec![Ok("1501m".to_string()), Ok("12s".to_string()), Err("0ms".to_string())];
            assert_eq!(exp, to_time_vec_msms(&duration));
        }

        #[test]
        fn days_human() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "1501m 12s";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn days_bot() {
            let duration = Duration::from_secs((24 * 3600) + 3672);
            let exp = "1501m 12s 0ms";
            assert_eq!(exp, &duration.robotize());
        }
    }

    mod nano_eternity {
        use std::time::Duration;
        use super::super::{NanoEternity, to_time_vec_msusns};

        #[test]
        fn nanos() {
            let duration = Duration::from_nanos(2134);
            let exp = vec![Err("0ms".to_string()), Ok("2us".to_string()), Ok("134ns".to_string())];
            assert_eq!(exp, to_time_vec_msusns(&duration));
        }

        #[test]
        fn nanos_human() {
            let duration = Duration::from_nanos(2134);
            let exp = "2us 134ns";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn nanos_bot() {
            let duration = Duration::from_nanos(2134);
            let exp = "0ms 2us 134ns";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn micros() {
            let duration = Duration::from_nanos(20_134);
            let exp = vec![Err("0ms".to_string()), Ok("20us".to_string()), Ok("134ns".to_string())];
            assert_eq!(exp, to_time_vec_msusns(&duration));
        }

        #[test]
        fn micros_human() {
            let duration = Duration::from_nanos(20_134);
            let exp = "20us 134ns";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn micros_bot() {
            let duration = Duration::from_nanos(20_134);
            let exp = "0ms 20us 134ns";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn millis() {
            let duration = Duration::from_nanos(2_134_567);
            let exp = vec![Ok("2ms".to_string()), Ok("134us".to_string()), Ok("567ns".to_string())];
            assert_eq!(exp, to_time_vec_msusns(&duration));
        }

        #[test]
        fn millis_human() {
            let duration = Duration::from_nanos(2_134_567);
            let exp = "2ms 134us 567ns";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn millis_bot() {
            let duration = Duration::from_nanos(2_134_567);
            let exp = "2ms 134us 567ns";
            assert_eq!(exp, &duration.robotize());
        }

        #[test]
        fn secs_are_dropped() {
            let duration = Duration::from_nanos(2_134_567_789);
            let exp = vec![Ok("134ms".to_string()), Ok("567us".to_string()), Ok("789ns".to_string())];
            assert_eq!(exp, to_time_vec_msusns(&duration));
        }

        #[test]
        fn secs_are_dropped_human() {
            let duration = Duration::from_nanos(2_134_567_789);
            let exp = "134ms 567us 789ns";
            assert_eq!(exp, &duration.humanize());
        }

        #[test]
        fn secs_are_dropped_bot() {
            let duration = Duration::from_nanos(2_134_567_789);
            let exp = "134ms 567us 789ns";
            assert_eq!(exp, &duration.robotize());
        }
    }
}
