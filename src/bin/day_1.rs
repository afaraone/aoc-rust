use std::{fs, ops::Rem};

const DATA_PATH: &str = "data/day_1_data.txt";
const DIAL_START: i32 = 50;

fn parse_directions(data: &str) -> Result<Vec<i32>, String> {
    data.lines()
        .enumerate()
        .map(|(line, instruction)| {
            parse_direction(instruction)
                .map_err(|e| format!("line: {} error: {}", line + 1, e))
        })
        .collect()
}

fn parse_direction(instruction: &str) -> Result<i32, String> {
    let (direction, clicks) = instruction.split_at(1);

    let clicks: Result<i32, String> = match clicks.parse::<i32>() {
        Ok(clicks) => Ok(clicks),
        Err(_) => return Err(format!("Unparseable clicks: {}", clicks)),
    };

    let direction = match direction {
        "L" => -clicks?,
        "R" => clicks?,
        _ => return Err(format!("unparseable direction: {}", direction)),
    };

    Ok(direction)
}

fn calculate_new_position_and_zero_hits(direction: i32, position: i32) -> (i32, i32, i32) {
    let mut hit_zero_count = 0;
    let mut landed_on_zero_count = 0;

    // add on full rotations to hit zero count
    hit_zero_count += (direction / 100).abs();

    let remainder_direction = direction.rem(100);

    let new_position: i32 = if (position + remainder_direction) < 0 {
        100 + (position + remainder_direction)
    } else {
        (position + remainder_direction).rem(100)
    };

    if new_position == 0 {
        hit_zero_count += 1;
        landed_on_zero_count += 1;
    } else if remainder_direction.is_positive() && (position + remainder_direction) > 100 && position > 0 {
        hit_zero_count += 1;
    } else if remainder_direction.is_negative() && remainder_direction.abs() > position && position > 0 {
        hit_zero_count += 1;
    }

    (new_position, landed_on_zero_count, hit_zero_count)
}

fn apply_directions(directions: Vec<i32>, starting_position: i32) -> (i32, i32, i32) {
    directions.into_iter().fold(
        (starting_position, 0, 0),
        |(previous_position, previous_landed_on_zero_count, previous_hit_zero_count), direction| {
            let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(direction, previous_position);

            (position, landed_on_zero_count + previous_landed_on_zero_count, previous_hit_zero_count + hit_zero_count)
        },
    )
}

fn main() {
    let data = match fs::read_to_string(DATA_PATH) {
        Ok(data) => data,
        Err(_) => {
            eprintln!("Failed to open file - path: {}", DATA_PATH);
            return;
        }
    };

    let directions = match parse_directions(&data) {
        Ok(directions) => directions,
        Err(e) => {
            eprintln!("Failed to parse directions - {}", e);
            return;
        }
    };

    let (final_position, landed_on_zero_count, hit_zero_count) = apply_directions(directions, DIAL_START);
    println!("Final position is {final_position}");
    println!("landed_on_zero_count is {landed_on_zero_count}");
    println!("hit_zero_count is {hit_zero_count}");
}

/*
- add unit tests
- sort out borrowing - stop unnecessary ownership
- custom errors
- Prefer &str instead of String where possible
*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_left_non_overflow() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(-40, 50);
        assert_eq!(position, 10);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 0);
    }

    #[test]
    fn test_left_non_overflow_to_zero() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(-50, 50);
        dbg!((position, landed_on_zero_count, hit_zero_count));
        assert_eq!(position, 0);
        assert_eq!(landed_on_zero_count, 1);
        assert_eq!(hit_zero_count, 1);
    }

    #[test]
    fn test_left_overflow_past_zero() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(-80, 50);
        assert_eq!(position, 70);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 1);
    }

    #[test]
    fn test_left_overflow_past_zero_several_times() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(-200, 50);
        assert_eq!(position, 50);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 2);
    }

    #[test]
    fn test_right_non_overflow() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(20, 50);
        assert_eq!(position, 70);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 0);
    }

    #[test]
    fn test_right_non_overflow_to_zero() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(50, 50);
        assert_eq!(position, 0);
        assert_eq!(landed_on_zero_count, 1);
        assert_eq!(hit_zero_count, 1);
    }

    #[test]
    fn test_right_overflow_past_zero() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(80, 50);
        assert_eq!(position, 30);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 1);
    }

    #[test]
    fn test_right_overflow_past_zero_several_times() {
        let (position, landed_on_zero_count, hit_zero_count) = calculate_new_position_and_zero_hits(200, 50);
        assert_eq!(position, 50);
        assert_eq!(landed_on_zero_count, 0);
        assert_eq!(hit_zero_count, 2);
    }

    #[test]
    fn tests_from_description() {
        assert_eq!(calculate_new_position_and_zero_hits(-68, 50), (82, 0, 1));
        assert_eq!(calculate_new_position_and_zero_hits(-30, 82), (52, 0, 0));
        assert_eq!(calculate_new_position_and_zero_hits(48, 52), (0, 1, 1));
        assert_eq!(calculate_new_position_and_zero_hits(-5, 0), (95, 0, 0));
        assert_eq!(calculate_new_position_and_zero_hits(60, 95), (55, 0, 1));
        assert_eq!(calculate_new_position_and_zero_hits(-55, 55), (0, 1, 1));
        assert_eq!(calculate_new_position_and_zero_hits(-1, 0), (99, 0, 0));
        assert_eq!(calculate_new_position_and_zero_hits(-99, 99), (0, 1, 1));
        assert_eq!(calculate_new_position_and_zero_hits(14, 0), (14, 0, 0));
        assert_eq!(calculate_new_position_and_zero_hits(-82, 14), (32, 0, 1));
    }

    // The dial starts by pointing at 50.
    // The dial is rotated L68 to point at 82.
    // The dial is rotated L30 to point at 52.
    // The dial is rotated R48 to point at 0.
    // The dial is rotated L5 to point at 95.
    // The dial is rotated R60 to point at 55.
    // The dial is rotated L55 to point at 0.
    // The dial is rotated L1 to point at 99.
    // The dial is rotated L99 to point at 0.
    // The dial is rotated R14 to point at 14.
    // The dial is rotated L82 to point at 32.

}
