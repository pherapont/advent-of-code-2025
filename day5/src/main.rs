use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::ops::RangeInclusive;

const INPUT_FILE: &str = "src/input.txt";

fn main() -> io::Result<()> {
    let file = File::open(INPUT_FILE)?;
    let reader = BufReader::new(file);
    let mut res: u64 = 0;

    // Создаём единый итератор по строкам с пробросом ошибок
    let mut lines = reader.lines();

    // 1. Читаем первую группу до пустой строки и парсим в Vec<RangeInclusive<i32>>
    let mut ranges: Vec<RangeInclusive<u64>> = Vec::new();
    for line in lines.by_ref() {
        let line = line?;
        if line.trim().is_empty() {
            break; // встретили пустую строку — переходим ко второй группе
        }

        // Парсим строку вида "10-20" в диапазон 10..=20
        if let Some((start, end)) = line.trim().split_once('-') {
            let start: u64 = start.parse().expect("не число");
            let end: u64 = end.parse().expect("не число");
            ranges.push(start..=end);
        }
    }

    // 2. Итератор `lines` остановился сразу ПОСЛЕ пустой строки.
    // Теперь обрабатываем вторую группу строк на основании `ranges`
    for line in lines {
        let line = line?;
        if line.trim().is_empty() {
            continue; // на случай пустой строки в самом конце файла
        }

        let num: u64 = line.trim().parse().expect("не число");
        if process_item(num, &ranges) {
            res += 1;
        }
    }
    println!("Part 1 rusult = {}", res);

    // Прямой счет не подходит - слишком долго
    //
    // Часть 2. Найти количество всех id свежих продуктов.
    let mut fresh_ids: HashSet<u64> = HashSet::new();
    let mut range_number = 0;
    for rng in ranges.into_iter() {
        println!("Range number: {}.", range_number);
        range_number += 1;
        for num in rng.into_iter() {
            fresh_ids.insert(num);
        }
    }

    println!("Part 2 result = {}", fresh_ids.len());

    Ok(())
}

fn process_item(value: u64, ranges: &[RangeInclusive<u64>]) -> bool {
    ranges.iter().any(|r| r.contains(&value))
}
