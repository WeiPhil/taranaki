use spin::RwLock;

use crate::base::{
    bitmap::DataFormat,
    spectrum::{Spectrum, SPECTRUM_SAMPLES},
    vector::*,
    Float, ScalarFloat,
};

use super::Pixel;

pub type AovData = Vec<Float>;

#[derive(Debug)]
pub struct GenericAov<T> {
    pub name: String,
    pub data_format: DataFormat,
    pub data: Vec<RwLock<T>>,
}

/// To provide a clean aov without possible loss of data we always wipe its content
/// To also copy the data use the clone_with_data function instead
impl<T: Default> Clone for GenericAov<T> {
    fn clone(&self) -> Self {
        let aov_data = self
            .data
            .iter()
            .map(|_| RwLock::new(T::default()))
            .collect();

        Self {
            name: self.name.clone(),
            data_format: self.data_format.clone(),
            data: aov_data,
        }
    }
}

impl<T: Default + Clone> GenericAov<T> {
    pub fn clone_with_data(&self) -> GenericAov<T> {
        let aov_data = self
            .data
            .iter()
            .map(|aov_lock| {
                let aov = aov_lock.read();
                RwLock::new(aov.clone())
            })
            .collect();
        Self {
            name: self.name.clone(),
            data_format: self.data_format.clone(),
            data: aov_data,
        }
    }
}

#[enum_dispatch(AovInterface)]
#[derive(Debug, Clone)]
pub enum Aov {
    AovSpectrum,
    AovVector3f,
    AovFloat,
}

impl Aov {
    pub fn name(&self) -> &str {
        match self {
            Aov::AovSpectrum(aov) => &aov.name,
            Aov::AovVector3f(aov) => &aov.name,
            Aov::AovFloat(aov) => &aov.name,
        }
    }

    pub fn clear(&self) {
        match self {
            Aov::AovSpectrum(aov) => aov
                .data
                .iter()
                .for_each(|data| *data.write() = Spectrum::zeros()),
            Aov::AovVector3f(aov) => aov
                .data
                .iter()
                .for_each(|data| *data.write() = Vector3f::zeros()),
            Aov::AovFloat(aov) => aov
                .data
                .iter()
                .for_each(|data| *data.write() = Float::from(0.0)),
        }
    }
}

#[derive(Debug, Clone)]
pub enum AovDataType {
    Spectrum,
    Vector3f,
    Float,
}

#[derive(Debug, Clone)]
pub struct AovDescription {
    name: String,
    data_format: DataFormat,
    data_type: AovDataType,
}

impl AovDescription {
    pub fn new(name: String, data_format: DataFormat, data_type: AovDataType) -> Self {
        AovDescription {
            name,
            data_format,
            data_type,
        }
    }
}

impl From<AovDescription> for Aov {
    fn from(aov_descr: AovDescription) -> Self {
        match aov_descr.data_type {
            AovDataType::Spectrum => Aov::AovSpectrum(AovSpectrum {
                name: aov_descr.name,
                data_format: aov_descr.data_format,
                data: Vec::new(),
            }),
            AovDataType::Vector3f => Aov::AovVector3f(AovVector3f {
                name: aov_descr.name,
                data_format: aov_descr.data_format,
                data: Vec::new(),
            }),
            AovDataType::Float => Aov::AovFloat(AovFloat {
                name: aov_descr.name,
                data_format: aov_descr.data_format,
                data: Vec::new(),
            }),
        }
    }
}

#[enum_dispatch]
pub trait AovInterface {
    fn init_data(&mut self, resolution: Vector2u);

    fn element_size(&self) -> usize;

    fn data_format(&self) -> DataFormat;

    fn filtered_flattened_data(&self, pixels: &Vec<RwLock<Pixel>>) -> Vec<Float>;

    fn filtered_flattened_f32_data(&self, pixels: &Vec<RwLock<Pixel>>, padding: usize) -> Vec<f32>;

    fn set_data_at(&self, index: usize, aov_data: &[Float]);

    fn add_data_at(&self, index: usize, aov_data: &[Float]);
}

type AovSpectrum = GenericAov<Spectrum>;
type AovVector3f = GenericAov<Vector3f>;
type AovFloat = GenericAov<Float>;

impl AovInterface for AovSpectrum {
    fn init_data(&mut self, resolution: Vector2u) {
        let aov_size = (resolution.x * resolution.y) as usize;
        self.data = std::iter::repeat_with(|| RwLock::new(Spectrum::zeros()))
            .take(aov_size)
            .collect();
    }

    #[inline]
    fn element_size(&self) -> usize {
        SPECTRUM_SAMPLES
    }

    fn data_format(&self) -> DataFormat {
        self.data_format
    }

    fn filtered_flattened_data(&self, pixels: &Vec<RwLock<Pixel>>) -> Vec<Float> {
        self.data
            .iter()
            .enumerate()
            .flat_map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    let value = aov_data_read / pixel_read.filter_weights;
                    Vec::from(value.as_slice())
                } else {
                    vec![Float::from(0.0); self.element_size()]
                }
            })
            .collect()
    }

    fn filtered_flattened_f32_data(&self, pixels: &Vec<RwLock<Pixel>>, padding: usize) -> Vec<f32> {
        self.data
            .iter()
            .enumerate()
            .flat_map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    let value = aov_data_read / pixel_read.filter_weights;
                    let mut vec: Vec<f32> = value
                        .into_iter()
                        .map(|val| ScalarFloat::from(*val) as f32)
                        .collect();
                    vec.extend(vec![0.0f32; padding]);
                    vec
                } else {
                    vec![0.0; self.element_size() + padding]
                }
            })
            .collect()
    }

    #[inline]
    fn set_data_at(&self, index: usize, aov_data: &[Float]) {
        for (target_data, source_data) in (*self.data[index].write())
            .as_mut_slice()
            .iter_mut()
            .zip(aov_data.iter())
        {
            *target_data = *source_data;
        }
    }

    #[inline]
    fn add_data_at(&self, index: usize, aov_data: &[Float]) {
        for (target_data, source_data) in (*self.data[index].write())
            .as_mut_slice()
            .iter_mut()
            .zip(aov_data.iter())
        {
            *target_data += *source_data;
        }
    }
}

impl AovInterface for AovVector3f {
    fn init_data(&mut self, resolution: Vector2u) {
        let aov_size = (resolution.x * resolution.y) as usize;
        self.data = std::iter::repeat_with(|| RwLock::new(Vector3f::zeros()))
            .take(aov_size)
            .collect();
    }

    #[inline]
    fn element_size(&self) -> usize {
        3
    }

    fn data_format(&self) -> DataFormat {
        self.data_format
    }

    fn filtered_flattened_data(&self, pixels: &Vec<RwLock<Pixel>>) -> Vec<Float> {
        self.data
            .iter()
            .enumerate()
            .flat_map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    let value = aov_data_read / pixel_read.filter_weights;
                    Vec::from(value.as_slice())
                } else {
                    vec![Float::from(0.0); self.element_size()]
                }
            })
            .collect()
    }

    fn filtered_flattened_f32_data(&self, pixels: &Vec<RwLock<Pixel>>, padding: usize) -> Vec<f32> {
        self.data
            .iter()
            .enumerate()
            .flat_map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    let value = aov_data_read / pixel_read.filter_weights;
                    let mut vec: Vec<f32> = value
                        .into_iter()
                        .map(|val| ScalarFloat::from(*val) as f32)
                        .collect();
                    vec.extend(vec![1.0f32; padding]);
                    vec
                } else {
                    vec![0.0; self.element_size() + padding]
                }
            })
            .collect()
    }

    #[inline]
    fn set_data_at(&self, index: usize, aov_data: &[Float]) {
        for (target_data, source_data) in self.data[index].write().iter_mut().zip(aov_data.iter()) {
            *target_data = *source_data;
        }
    }

    #[inline]
    fn add_data_at(&self, index: usize, aov_data: &[Float]) {
        for (target_data, source_data) in self.data[index].write().iter_mut().zip(aov_data.iter()) {
            *target_data += *source_data;
        }
    }
}

impl AovInterface for AovFloat {
    fn init_data(&mut self, resolution: Vector2u) {
        let aov_size = (resolution.x * resolution.y) as usize;
        self.data = std::iter::repeat_with(|| RwLock::new(Float::from(0.0)))
            .take(aov_size)
            .collect();
    }

    #[inline]
    fn element_size(&self) -> usize {
        1
    }

    fn data_format(&self) -> DataFormat {
        self.data_format
    }

    fn filtered_flattened_data(&self, pixels: &Vec<RwLock<Pixel>>) -> Vec<Float> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    aov_data_read / pixel_read.filter_weights
                } else {
                    Float::from(0.0)
                }
            })
            .collect()
    }

    fn filtered_flattened_f32_data(&self, pixels: &Vec<RwLock<Pixel>>, padding: usize) -> Vec<f32> {
        self.data
            .iter()
            .enumerate()
            .flat_map(|(i, aov_data)| {
                let pixel_read = pixels[i as usize].read();
                let aov_data_read = *aov_data.read();
                if pixel_read.filter_weights != 0.0 {
                    vec![
                        (ScalarFloat::from(aov_data_read)
                            / ScalarFloat::from(pixel_read.filter_weights))
                            as f32;
                        1 + padding
                    ]
                } else {
                    vec![0.0; 1 + padding]
                }
            })
            .collect()
    }

    #[inline]
    fn set_data_at(&self, index: usize, aov_data: &[Float]) {
        *self.data[index].write() = aov_data[0];
    }

    #[inline]
    fn add_data_at(&self, index: usize, aov_data: &[Float]) {
        *self.data[index].write() += aov_data[0];
    }
}
