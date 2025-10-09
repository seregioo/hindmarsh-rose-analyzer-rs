pub mod statistics {
    pub fn mean(data: &[f64]) -> f64 {
        data.iter().sum::<f64>() / data.len() as f64
    }

    pub fn std_dev(data: &[f64]) -> f64 {
        let m = mean(data);
        let variance = data.iter().map(|v| (v - m).powi(2)).sum::<f64>() / data.len() as f64;
        variance.sqrt()
    }
}
