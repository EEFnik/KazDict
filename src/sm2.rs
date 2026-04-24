#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sm2Result {
    pub ease_factor: f64,
    pub interval: i64,
    pub repetitions: i64,
}

pub fn calculate(grade: u8, ease_factor: f64, interval: i64, repetitions: i64) -> Sm2Result {
    let new_ef =
        (ease_factor + 0.1 - (5.0 - grade as f64) * (0.08 + (5.0 - grade as f64) * 0.02)).max(1.3);

    if grade < 3 {
        return Sm2Result {
            ease_factor: new_ef,
            interval: 1,
            repetitions: 0,
        };
    }

    let new_interval = match repetitions {
        0 => 1,
        1 => 6,
        _ => (interval as f64 * new_ef).round() as i64,
    };

    Sm2Result {
        ease_factor: new_ef,
        interval: new_interval,
        repetitions: repetitions + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wrong_answer_resets() {
        let r = calculate(1, 2.5, 10, 5);
        assert_eq!(r.interval, 1);
        assert_eq!(r.repetitions, 0);
    }

    #[test]
    fn test_first_correct() {
        let r = calculate(4, 2.5, 0, 0);
        assert_eq!(r.interval, 1);
        assert_eq!(r.repetitions, 1);
    }

    #[test]
    fn test_second_correct() {
        let r = calculate(4, 2.5, 1, 1);
        assert_eq!(r.interval, 6);
        assert_eq!(r.repetitions, 2);
    }

    #[test]
    fn test_interval_grows() {
        let r = calculate(5, 2.5, 6, 2);
        assert!(r.interval > 6);
    }

    #[test]
    fn test_ef_floor() {
        let r = calculate(0, 1.3, 1, 0);
        assert!(r.ease_factor >= 1.3);
    }
}
