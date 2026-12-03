use aoc_lib::file_lib::read_file_as_string;

static COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn main() {
    let input =
        read_file_as_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/input.txt")).expect("REASON");
    //let input = "obbvb";
    //let input = "ovbbb";
    let mut waypoints: Vec<char> = input.chars().collect();
    //r -> 1 -> o -> 3 -> b -> 6 -> b -> 1 -> v -> 5 -> b
    let mut total_dist = total_distance(&waypoints);

    println!("With all these waypoints the total dist is: {total_dist}");

    //part2
    let mut current_wp = 'r';

    //look at the current wp, the furthest away is always the same wp so we first try to find
    //that in the vector and try to move it directly after it, if there is no wp of the same
    //value we go to the next lower
    waypoints = rearrange(&waypoints);
    total_dist = total_distance(&waypoints);
    println!("With all these juicy rearanged waypoints the total dist is: {total_dist}");
}

fn total_distance(waypoints: &[char]) -> i64 {
    let mut total_dist: i64 = 0;
    let mut prev = 'r';
    let mut next = 'o';
    for wp in waypoints {
        next = *wp;
        let dist = distance(prev, next);
        //println!("Distance between {} and {} is {}", &prev, &next, &dist);
        total_dist += &dist;
        prev = next;
    }
    total_dist
}

fn distance(current: char, target: char) -> i64 {
    let mut current_index: i64 = -1;
    let mut target_index: i64 = -1;
    for i in 0..6 {
        if COLORS[i] == target {
            target_index = i as i64;
        }
        if COLORS[i] == current {
            current_index = i as i64;
        }
        if current_index != -1 && target_index != -1 {
            let diff = target_index - current_index;
            return if diff <= 0 { diff + 6 } else { diff };
        }
    }
    return 0;
}

fn rearrange(waypoints: &[char]) -> Vec<char> {
    let mut remaining = [0usize; 6];
    for wp in waypoints {
        let index = COLORS
            .iter()
            .position(|color| color == wp)
            .expect("invalid waypoint color");
        remaining[index] += 1;
    }

    let mut current = 'r';
    let mut rearranged = Vec::with_capacity(waypoints.len());
    for _ in 0..waypoints.len() {
        let next = (0..COLORS.len())
            .filter(|&index| remaining[index] > 0)
            .max_by_key(|&index| distance(current, COLORS[index]))
            .expect("a remaining instruction must exist");
        current = COLORS[next];
        rearranged.push(current);
        remaining[next] -= 1;
    }
    rearranged
}
