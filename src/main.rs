use std::env::current_dir;
use std::time::Instant;
use csv::Writer;
use csv::WriterBuilder;

use crate::kmp::{AutoSearch, BaseSearch, KMP};

fn time_measurement(searcher: &impl BaseSearch, count_iters: usize) -> f64 {
    let root = current_dir().unwrap();
    let file = root.join("harry_potter.txt");
    let buf = std::fs::read(file).unwrap();
    let text = String::from_utf8(buf).unwrap();
    let mut time_res = Vec::with_capacity(count_iters);
    for _ in 0..count_iters {
        let start = Instant::now();
        searcher.search(&text);
        time_res.push(start.elapsed().as_micros());
    }
    let mean_time = (time_res.iter().sum::<u128>() as f64) / (count_iters as f64);
    mean_time
}

fn write_time(fname: &str, wtr: &mut Writer<std::fs::File>, searcher: &impl BaseSearch) {
    let t1 = time_measurement(searcher, 10);
    let t2 = time_measurement(searcher, 100);
    let t3 = time_measurement(searcher, 1000);
    wtr.write_record(&[fname.to_string(), t1.to_string(), t2.to_string(), t3.to_string()]).unwrap();
}

pub(crate) mod kmp;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = current_dir().unwrap();
    let path = root.join("time_measurement.csv");
    let mut wtr: Writer<std::fs::File> = WriterBuilder::new().delimiter(b';').from_path(path)?;
    wtr.write_record(&["Имя метода", "среднее время за 10 раз, мс", "среднее время за 100 раз, мс", "среднее время за 1000 раз, мс"])?;
    let mask = "Dursley";
    let k = KMP::new(mask.to_string());
    write_time("KMP", &mut wtr, &k);
    let a = AutoSearch::new(mask);
    write_time("Auto", &mut wtr, &a);
    Ok(())
}
