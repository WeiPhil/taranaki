extern crate hypothesis;

#[cfg(feature = "rgb")]
#[cfg(test)]
mod furnace {
    use hypothesis::TTest;
    use std::path::PathBuf;
    use taranaki_core::{
        base::{filemanager::FileManager, vector::Point2f, ScalarFloat},
        integrators::{Integrator, SamplingIntegratorInterface},
        renderjob::RenderJob,
        samplers::SamplerInterface,
        sensors::SensorInterface,
    };

    /// This test performs a statistical furnace test. The camera is enclosed in a box where
    /// every face both has an emitted radiance of 1 and an albedo of 0.5.
    /// The irradiance at the camera is the same in every direction and corresponds
    /// to a geometric series with coefficient 1 and ratio = albedo
    /// implying the irradiance at the camera simply should equal 1/(1-albedo)
    #[test]
    fn furnace_pathbsdf() {
        FileManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = FileManager::resolve("tests/scenes/furnace_pathbsdf.tnki").unwrap();

        let samples_per_pixel = 10000;
        let render_job = RenderJob::new(filename, PathBuf::from(""), false);

        let scene = render_job.scene();

        let mut sampler = scene.sampler.clone();

        let integrator = match &scene.integrator {
            Integrator::SamplingIntegrator(integrator) => integrator,
            Integrator::PssmltIntegrator(_) => {
                panic!("The test only supports sampling integrators")
            }
        };

        let mut ttest = TTest::new(0.05);
        for _ in 0..samples_per_pixel {
            let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

            let (mut ray, _) = scene
                .sensor
                .sample_ray(Point2f::from(pixel_pos), &mut sampler);

            let (radiance_estimate, _) = integrator.sample(&mut ray, &scene, &mut sampler);
            ttest.add_value(ScalarFloat::from(radiance_estimate[0]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[1]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[2]) as f64);
        }
        let result = ttest.one_sample_ttest(2.0);

        println!("{}", result.clone().unwrap());
        assert!(result.is_ok());
    }

    /// This test performs a statistical furnace test. The camera is enclosed in a box where
    /// every face both has an emitted radiance of 1 and an albedo of 0.5.
    /// The irradiance at the camera is the same in every direction and corresponds
    /// to a geometric series with coefficient 1 and ratio = albedo
    /// implying the irradiance at the camera simply should equal 1/(1-albedo)
    #[test]
    fn furnace_pathnee() {
        FileManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = FileManager::resolve("tests/scenes/furnace_pathnee.tnki").unwrap();

        let samples_per_pixel = 10000;
        let render_job = RenderJob::new(filename, PathBuf::from(""), false);

        let scene = render_job.scene();
        let mut sampler = scene.sampler.clone();

        let integrator = match &scene.integrator {
            Integrator::SamplingIntegrator(integrator) => integrator,
            Integrator::PssmltIntegrator(_) => {
                panic!("The test only supports sampling integrators")
            }
        };

        let mut ttest = TTest::new(0.05);
        for _ in 0..samples_per_pixel {
            let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

            let (mut ray, _) = scene
                .sensor
                .sample_ray(Point2f::from(pixel_pos), &mut sampler);

            let (radiance_estimate, _) = integrator.sample(&mut ray, &scene, &mut sampler);
            ttest.add_value(ScalarFloat::from(radiance_estimate[0]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[1]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[2]) as f64);
        }
        let result = ttest.one_sample_ttest(2.0);

        println!("{}", result.clone().unwrap());
        assert!(result.is_ok());
    }

    /// This test performs a statistical furnace test. The camera is enclosed in a box where
    /// every face both has an emitted radiance of 1 and an albedo of 0.5.
    /// The irradiance at the camera is the same in every direction and corresponds
    /// to a geometric series with coefficient 1 and ratio = albedo
    /// implying the irradiance at the camera simply should equal 1/(1-albedo)
    #[test]
    fn furnace_path() {
        FileManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = FileManager::resolve("tests/scenes/furnace_path.tnki").unwrap();

        let samples_per_pixel = 10000;
        let render_job = RenderJob::new(filename, PathBuf::from(""), false);

        let scene = render_job.scene();
        let mut sampler = scene.sampler.clone();

        let integrator = match &scene.integrator {
            Integrator::SamplingIntegrator(integrator) => integrator,
            Integrator::PssmltIntegrator(_) => {
                panic!("The test only supports sampling integrators")
            }
        };

        let mut ttest = TTest::new(0.05);
        for _ in 0..samples_per_pixel {
            let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

            let (mut ray, _) = scene
                .sensor
                .sample_ray(Point2f::from(pixel_pos), &mut sampler);

            let (radiance_estimate, _) = integrator.sample(&mut ray, &scene, &mut sampler);
            ttest.add_value(ScalarFloat::from(radiance_estimate[0]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[1]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[2]) as f64);
        }
        let result = ttest.one_sample_ttest(2.0);

        println!("{}", result.clone().unwrap());
        assert!(result.is_ok());
    }

    /// This test performs a statistical furnace test. The camera is enclosed in a box where
    /// every face both has an emitted radiance of 1 and an albedo of 0.5.
    /// The irradiance at the camera is the same in every direction and corresponds
    /// to a geometric series with coefficient 1 and ratio = albedo
    /// implying the irradiance at the camera simply should equal 1/(1-albedo)
    #[test]
    fn furnace_pathvol() {
        FileManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = FileManager::resolve("tests/scenes/furnace_pathvol.tnki").unwrap();

        let samples_per_pixel = 10000;
        let render_job = RenderJob::new(filename, PathBuf::from(""), false);

        let scene = render_job.scene();
        let mut sampler = scene.sampler.clone();

        let integrator = match &scene.integrator {
            Integrator::SamplingIntegrator(integrator) => integrator,
            Integrator::PssmltIntegrator(_) => {
                panic!("The test only supports sampling integrators")
            }
        };

        let mut ttest = TTest::new(0.05);
        for _ in 0..samples_per_pixel {
            let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

            let (mut ray, _) = scene
                .sensor
                .sample_ray(Point2f::from(pixel_pos), &mut sampler);

            let (radiance_estimate, _) = integrator.sample(&mut ray, &scene, &mut sampler);
            ttest.add_value(ScalarFloat::from(radiance_estimate[0]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[1]) as f64);
            ttest.add_value(ScalarFloat::from(radiance_estimate[2]) as f64);
        }
        let result = ttest.one_sample_ttest(2.0);

        println!("{}", result.clone().unwrap());
        assert!(result.is_ok());
    }
}
