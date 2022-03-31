use crate::base::Int;

use super::ScalarFloat;
/**
 *  A probabilty mass function (pmf) defining a discrete probability distribution.
 *  Given a uniform 1D sample the Pmf can be sampled and give back a corresponding index and probability.
*/
#[derive(Debug, Clone)]
pub struct Pmf {
    /// The associated cumulative distribution function
    cdf: Vec<ScalarFloat>,
    /// The unormalized sum of the probability values
    sum: ScalarFloat,
    /// The normalization factor used (1.0/sum)
    normalization: ScalarFloat,
    // Wether the pmf and cdf are correctly initialized
    is_valid: bool,
}

impl Pmf {
    /// Constructs a new empty pmf and reserves enough space for the given sample space size
    pub fn new(space_size: usize) -> Pmf {
        let mut cdf = Vec::with_capacity(space_size + 1);
        // For convenient computation we always store a zero at index 0
        cdf.push(0.0);
        Pmf {
            cdf,
            sum: 0.0,
            normalization: 0.0,
            is_valid: false,
        }
    }

    /// Adds an unormalized probability value to the cdf
    pub fn add_value(&mut self, value: ScalarFloat) {
        self.cdf.push(self.cdf[self.cdf.len() - 1] + value)
    }

    /// Returns the probability for the given index in [0,space_size)
    pub fn probability(&self, index: usize) -> ScalarFloat {
        self.cdf[index + 1] - self.cdf[index]
    }

    /// Returns the current sample space size of the pmf
    pub fn curr_space_size(&self) -> usize {
        self.cdf.len() - 1
    }

    /// Normalizes the cdf stored and
    pub fn normalize(&mut self) {
        if !self.is_valid {
            self.sum = self.cdf[self.cdf.len() - 1];
            if self.sum > 0.0 {
                self.normalization = 1.0 / self.sum;
                for i in 1..self.cdf.len() {
                    self.cdf[i] *= self.normalization;
                }
            }
            self.is_valid = true;
        } else {
            warn!("pmf already normalized!");
        }
    }

    /// Returns the unormalized sum of the added probabilities
    pub fn sum(&self) -> ScalarFloat {
        self.sum
    }

    /// Return true if the pmf and associated cdf are valid (i.e. `normalize` has been called)
    pub fn is_valid(&self) -> bool {
        self.is_valid
    }

    /// Returns the index associated with the uniformly distributed sample
    pub fn sample(&self, sample: ScalarFloat) -> usize {
        debug_assert!(self.cdf.len() > 1);
        // This panics if any NaN is encountered in the cdf
        // Note that we shift by 1 the index to get it to be in [0,sample_space_size)

        (self.cdf.partition_point(|&x| x < sample) as Int - 1)
            .max(0)
            .min((self.cdf.len() - 2) as Int) as usize
    }

    /**
     *  Returns the index associated with the uniformly distributed sample
     *  and renormalizes the sample value for subsequent re-use
     */
    pub fn sample_reuse(&self, sample: &mut ScalarFloat) -> usize {
        debug_assert!(self.cdf.len() > 1);
        // This panics if any NaN is encountered in the cdf
        // Note that we shift by 1 the index to get it to be in [0,sample_space_size)
        let index = self.sample(*sample);
        *sample = (*sample - self.cdf[index]) / (self.probability(index));
        index
    }

    /**
     *  Returns the index associated with the uniformly distributed sample
     *  and renormalizes the sample value for subsequent re-use
     */
    pub fn sample_reuse_pdf(&self, sample: &mut ScalarFloat) -> (usize, ScalarFloat) {
        debug_assert!(self.cdf.len() > 1);
        // This panics if any NaN is encountered in the cdf
        // Note that we shift by 1 the index to get it to be in [0,sample_space_size)
        let index = self.sample(*sample);
        let pdf = self.probability(index);
        *sample = (*sample - self.cdf[index]) / pdf;
        (index, pdf)
    }

    /**
     *  Returns the index associated with the uniformly distributed sample
     *  aswell as the probability associated with it.
     */
    pub fn sample_pdf(&self, sample: ScalarFloat) -> (usize, ScalarFloat) {
        // This panics if any NaN is encountered
        let index = self.sample(sample);
        (index, self.probability(index))
    }
}
