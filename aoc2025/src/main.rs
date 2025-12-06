use std::fs;
use std::time::Instant;

fn main() {
    let inst = Instant::now();
    //aoe02();
    //aoe03("input03.txt");
    //aoe04("input04.txt");
    //aoe05("input05.txt");
    aoe06("input06.txt");

    println!(
        "Execution: {}ms {}ns",
        inst.elapsed().as_millis(),
        inst.elapsed().as_nanos()
    );
}

#[allow(dead_code)]
fn aoe06(fin: &str) {
    let input = fs::read_to_string(fin)
        .expect("no file")
        .split_terminator('\n')
        .map(String::from)
        .collect::<Vec<String>>();

    let mut ops: Vec<(char, (usize, usize))> = vec![];
    let mut op: char = ' ';
    let mut start: usize = 0;
    let mut iter = input[input.len() - 1].chars().enumerate();
    loop {
        if let Some(c) = iter.next() {
            if c.1 != ' ' {
                if c.0 != 0 {
                    ops.push((op, (start, c.0 - 1)));
                }
                op = c.1;
                start = c.0;
            }
        } else {
            ops.push((op, (start, input[input.len() - 1].len())));
            break;
        }
    }

    let mut total = 0;
    for op in &ops {
        let mut local_total = 0;
        for line in input.iter().take(input.len() - 1) {
            let n = line[op.1.0..op.1.1]
                .chars()
                .map(String::from)
                .collect::<String>()
                .trim()
                .parse::<u128>()
                .expect("woops");

            match op.0 {
                '*' => {
                    if local_total == 0 {
                        local_total = n;
                    } else {
                        local_total *= n;
                    }
                }
                '+' => local_total += n,
                _ => panic!("woop"),
            };
        }

        total += local_total;
    }

    println!("Total 1: {}", total);

    let mut total = 0;
    for op in &ops {
        let mut local_total = 0;
        let mut ns: Vec<u128> = vec![];

        for c in op.1.0..op.1.1 {
            let mut n_string = String::new();
            for line in input.iter().take(input.len() - 1) {
                let c = &line.chars().nth(c).unwrap();

                if c.is_ascii_digit() {
                    n_string += &c.to_string();
                }
            }
            ns.push(n_string.parse::<u128>().unwrap());
        }

        for n in ns {
            match op.0 {
                '*' => {
                    if local_total == 0 {
                        local_total = n;
                    } else {
                        local_total *= n;
                    }
                }
                '+' => local_total += n,
                _ => panic!("woop"),
            };
        }

        total += local_total;
    }

    println!("Total 2: {}", total);
}

#[allow(dead_code)]
fn aoe05(fin: &str) {
    let mut ranges: Vec<(u128, u128)> = vec![];
    let mut to_check: Vec<u128> = vec![];
    fs::read_to_string(fin)
        .expect("no file")
        .split_terminator('\n')
        .filter(|x| !x.is_empty())
        .for_each(|x| {
            let mut split = x.trim().split('-');
            let count = split.clone().count();
            if count == 0 {
            } else if count == 1 {
                to_check.push(
                    split
                        .next()
                        .unwrap()
                        .parse::<u128>()
                        .expect("failure parsing int"),
                );
            } else {
                ranges.push((
                    split
                        .next()
                        .unwrap()
                        .parse::<u128>()
                        .expect("failure parsing int"),
                    split
                        .next()
                        .unwrap()
                        .parse::<u128>()
                        .expect("failure parsing int"),
                ));
            }
        });

    ranges.sort();

    let mut count = 0;
    'outer: for n in &to_check {
        for valid_range in &ranges {
            if n >= &valid_range.0 && n <= &valid_range.1 {
                count += 1;
                continue 'outer;
            }
        }
    }

    println!("Total: {}", count);

    let mut merged_ranges: Vec<(u128, u128)> = vec![];
    let mut iter = ranges.iter();
    let mut left_range = *iter.next().unwrap();
    let mut right_range = *iter.next().unwrap();
    loop {
        if right_range.0 <= left_range.1 {
            if right_range.1 >= left_range.1 {
                left_range = (left_range.0, right_range.1);
            }
        } else {
            merged_ranges.push(left_range);
            left_range = right_range;
        }

        if let Some(nr) = iter.next() {
            right_range = *nr;
        } else {
            merged_ranges.push(left_range);
            break;
        }
    }

    let mut total = 0;
    for range in merged_ranges {
        total += range.1 - range.0 + 1;
    }

    println!("Total 2: {}", total);
}

#[allow(dead_code)]
fn aoe04(fin: &str) {
    let mut input: Vec<Vec<bool>> = fs::read_to_string(fin)
        .expect("no file")
        .split_terminator('\n')
        .map(|x| x.trim().chars().map(|x| x == '@').collect::<Vec<bool>>())
        .collect();

    let mut total = 0;
    let mut added = 1;
    while added != 0 {
        added = 0;
        let mut input_copy = input.clone();
        for i in 0..input.len() {
            for j in 0..input[i].len() {
                if !input[i][j] {
                    continue;
                }

                let adj = [
                    get_bool_from_2d_vec_or_default(&input, i - 1, j - 1),
                    get_bool_from_2d_vec_or_default(&input, i - 1, j),
                    get_bool_from_2d_vec_or_default(&input, i - 1, j + 1),
                    get_bool_from_2d_vec_or_default(&input, i, j - 1),
                    get_bool_from_2d_vec_or_default(&input, i, j + 1),
                    get_bool_from_2d_vec_or_default(&input, i + 1, j - 1),
                    get_bool_from_2d_vec_or_default(&input, i + 1, j),
                    get_bool_from_2d_vec_or_default(&input, i + 1, j + 1),
                ]
                .iter()
                .copied()
                .flatten()
                .filter(|x| x == &true)
                .collect::<Vec<bool>>();

                if adj.len() < 4 {
                    total += 1;
                    added += 1;
                    input_copy[i][j] = false;
                }
            }
        }

        input = input_copy;
    }

    println!("Total: {}", total);
}

fn get_bool_from_2d_vec_or_default(vec: &[Vec<bool>], i: usize, j: usize) -> Option<bool> {
    let binding = vec![];
    vec.get(i).unwrap_or(&binding).get(j).copied()
}

#[allow(dead_code)]
fn aoe03(fin: &str) {
    let mut total: u128 = 0;
    let digit_count = 12;

    let input: Vec<Vec<u32>> = fs::read_to_string(fin)
        .expect("no file")
        .split_terminator('\n')
        .map(|x| {
            x.trim()
                .chars()
                .map(|x| x.to_digit(10).expect("Failure parsing input nr"))
                .collect()
        })
        .collect();

    for line in input {
        let mut result: Vec<u32> = Vec::with_capacity(digit_count);

        for (i, c) in line.iter().enumerate() {
            let remainder = line.len() - i;

            while digit_count - result.len() < remainder {
                if let Some(r) = result.pop() {
                    if r < *c {
                        continue;
                    } else {
                        result.push(r);
                        break;
                    }
                } else {
                    break;
                }
            }

            if result.len() < digit_count {
                result.push(*c);
            }
        }

        let result_n = result
            .iter()
            .map(|x| x.to_string())
            .collect::<String>()
            .parse::<u128>()
            .unwrap();

        total += result_n;
    }

    println!("Total 2: {}", total);
}

#[allow(dead_code)]
fn aoe02() {
    let input: Vec<(String, String)> = fs::read_to_string("input02.txt")
        .expect("no file")
        .split(',')
        .map(|x| {
            let mut s = x.trim().split('-');
            (s.next().unwrap().to_string(), s.next().unwrap().to_string())
        })
        .collect();

    let mut total = 0;
    for pair in input.clone() {
        if pair.0.len() % 2 != 0 && pair.1.len() % 2 != 0 {
            continue;
        }

        let s = pair.0.parse::<usize>().expect("booo!");
        let e = pair.1.parse::<usize>().expect("booo!");

        for x in s..e + 1 {
            let s = x.to_string();

            let half = s.len() / 2;

            if s[0..half] == s[half..] {
                total += x;
            }
        }
    }

    println!("Total 1: {}", total);

    let mut total = 0;
    for pair in input {
        let s = pair.0.parse::<usize>().expect("boo!");
        let e = pair.1.parse::<usize>().expect("boo!");

        let tmp = s..e + 1;
        for x in tmp {
            let s = x.to_string();
            let s_len = s.len();
            let chars = s.chars().collect::<Vec<char>>();

            let half = s_len / 2;

            for l in 1..half + 1 {
                if s_len % l != 0 {
                    continue;
                }

                let range = 0..l;

                let mut prev = 0;
                let mut prev_string = "".to_string();
                let mut success = true;
                for j in 1..s_len / l + 1 {
                    let nr = prev..range.end * j;

                    if prev == 0 {
                        prev_string = chars[nr.start..nr.end].iter().collect::<String>();
                        prev = nr.end;
                        continue;
                    }

                    prev = nr.end;

                    let ns = chars[nr.start..nr.end].iter().collect::<String>();

                    if ns != prev_string {
                        success = false;
                        break;
                    }

                    prev_string = ns;
                }

                if success {
                    total += x;
                    break;
                }
            }
        }
    }

    println!("Total 2: {}", total);
}
