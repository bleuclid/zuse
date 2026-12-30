//! Resample matched rounds across all four arms, independently per program.
use super::*;
use crate::six::bootstrap::Draws;
use serde_json::Value;
pub(super) const NAMES: [&str; 6] = ["alloc", "aosoa", "classic", "generics", "huffman", "webapp"];
const ARMS: [&str; 4] = ["stock", "tuned", "previous", "current"];
const METRICS: [&str; 2] = ["wall_s", "cycles"];
type App = [[[f64; 12]; 4]; 2];
pub(super) fn measurements() -> Result<Vec<App>> {
    let mut result = vec![];
    for name in NAMES {
        let text = fs::read_to_string(format!("{}/ec2/{name}.jsonl", refresh::ROOT))?;
        let rows = text
            .lines()
            .map(serde_json::from_str::<Value>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert_eq!(rows.len(), 48);
        let mut app = [[[0.; 12]; 4]; 2];
        let mut hashes = [None; 4];
        let checksum = rows[0]["checksum"].as_str().unwrap();
        for r in &rows {
            assert_eq!(r["checksum"], checksum);
            assert_eq!(r["workload"], name);
            if name == "webapp" {
                assert_eq!(r["requests"], 2000);
            }
            let a = ARMS.iter().position(|&s| r["arm"] == s).unwrap();
            let i = r["round"].as_u64().unwrap() as usize;
            let hash = r["sha256"].as_str().unwrap();
            assert_eq!(*hashes[a].get_or_insert(hash), hash);
            for (m, key) in METRICS.iter().enumerate() {
                assert_eq!(app[m][a][i], 0.);
                let x = r[key].as_f64().unwrap();
                assert!(x > 0.);
                app[m][a][i] = x;
            }
        }
        result.push(app);
    }
    Ok(result)
}
fn estimates(data: &[App], metric: usize, mut rng: Option<&mut Draws>) -> [[f64; 5]; 7] {
    let mut scores = [[0.; 5]; 7];
    for (i, app) in data.iter().enumerate() {
        let draw: [usize; 12] = std::array::from_fn(|j| rng.as_mut().map_or(j, |r| r.round()));
        let [a, b, c, d] = app[metric].map(|v| median(draw.map(|j| v[j]).to_vec()));
        scores[i] = [a / b, a / c, a / d, b / d, c / d];
    }
    scores[6] =
        std::array::from_fn(|j| geomean(&scores[..6].iter().map(|s| s[j]).collect::<Vec<_>>()));
    scores
}
pub fn run() -> Result<()> {
    let data = measurements()?;
    for (i, metric) in METRICS.iter().enumerate() {
        let mut rng = Draws::new(30087);
        let point = estimates(&data, i, None);
        let reps: Vec<_> = (0..5000)
            .map(|_| estimates(&data, i, Some(&mut rng)).map(|s| s[4]))
            .collect();
        println!("{metric} tuned_vs_stock old_vs_stock current_vs_stock current_vs_tuned current_vs_old current_vs_old_95pct");
        for (j, name) in NAMES.into_iter().chain(["suite"]).enumerate() {
            let mut v: Vec<_> = reps.iter().map(|s| s[j]).collect();
            v.sort_unstable_by(f64::total_cmp);
            print!("{name}");
            for x in point[j] {
                print!(" {x:.5}");
            }
            println!(" {:.5}–{:.5}", v[125], v[4874]);
        }
    }
    Ok(())
}
