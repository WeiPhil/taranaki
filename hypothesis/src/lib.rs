use statrs::distribution::ContinuousCDF;
use statrs::distribution::StudentsT;

pub struct TTest {
    data: Vec<f64>,
    significance_level: f64,
}

impl TTest {
    pub fn new(significance_level: f64) -> TTest {
        TTest {
            data: Vec::new(),
            significance_level,
        }
    }

    pub fn with_data(self, data: Vec<f64>) -> TTest {
        TTest { data, ..self }
    }

    pub fn add_value(&mut self, value: f64) {
        assert!(value.is_finite());
        self.data.push(value)
    }

    pub fn one_sample_ttest(&self, mu_0: f64) -> Result<String, String> {
        let sample_size = self.data.len();
        let dof = (sample_size - 1) as f64;
        let inv_n = 1.0 / sample_size as f64;

        // Compute the sample mean
        let mut sample_mean = 0.0;
        for elem in self.data.iter() {
            sample_mean += *elem;
        }
        sample_mean = sample_mean * inv_n;
        // Compute the sample standard deviation
        let mut sample_std_dev = 0.0;
        for elem in self.data.iter() {
            let dif = *elem - sample_mean;
            sample_std_dev += dif * dif;
        }
        sample_std_dev = (sample_std_dev / dof).sqrt();

        let t = (sample_mean - mu_0).abs() * (sample_size as f64 / sample_std_dev).sqrt();

        let students_t = StudentsT::new(0.0, 1.0, dof).unwrap();

        let p_value = 2.0 * (1.0 - students_t.cdf(t));

        if p_value < self.significance_level {
            Err(format!("The one-sample t-test rejected the null hypothesis (failure) with p-value = {} and significance_level = {}",p_value,self.significance_level))
        } else {
            Ok(format!("The one-sample t-test failed to reject the null hypothesis (success) with p-value = {} and significance_level = {}",p_value,self.significance_level))
        }
    }
}
