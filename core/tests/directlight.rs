extern crate hypothesis;

#[cfg(feature = "rgb")]
#[cfg(test)]
mod directlight {
    use hypothesis::TTest;
    use std::path::PathBuf;
    use taranaki_core::base::pathmanager::PathManager;
    use taranaki_core::integrators::{Integrator, SamplingIntegratorInterface};
    use taranaki_core::samplers::SamplerInterface;
    use taranaki_core::sceneparser::SceneParser;
    use taranaki_core::{base::vector::Point2f, sensors::SensorInterface};

    /// The following tests make use of the derivation described in Arvo's thesis (equations 3.1 to 3.3)
    /// to statistically test and compare the analytical integration of a diffuse bsdf  
    /// illuminated by an area light against the different integrators used in Taranaki.
    #[test]
    fn directlight1() {
        PathManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = PathManager::resolve("tests/scenes/directlight_1.tnki").unwrap();

        let ref_value = 0.0898394;

        let test_scenes = SceneParser::parse_multi_scene_from_file(filename);

        for scene in test_scenes {
            let sample_count = 10000;
            let mut sampler = scene.sampler.clone();

            let integrator = match &scene.integrator {
                Integrator::Sampling(integrator) => integrator,
                Integrator::Mlt(_) => panic!("The test only supports sampling integrators"),
            };

            let mut ttest = TTest::new(0.05);
            for _ in 0..sample_count {
                let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

                let (mut ray, _) = scene
                    .sensor
                    .sample_ray(Point2f::from(pixel_pos), &mut sampler);

                let radiance_estimate = integrator.sample(&mut ray, &scene, &mut sampler);
                ttest.add_value(radiance_estimate[0] as f64);
                ttest.add_value(radiance_estimate[1] as f64);
                ttest.add_value(radiance_estimate[2] as f64);
            }
            let result = ttest.one_sample_ttest(ref_value);

            println!("{} : {}", scene.name, result.clone().unwrap());
            assert!(result.is_ok());
        }
    }

    /// The following tests make use of the derivation described in Arvo's thesis (equations 3.1 to 3.3)
    /// to statistically test and compare the analytical integration of a diffuse bsdf  
    /// illuminated by an area light against the different integrators used in Taranaki.
    #[test]
    fn directlight2() {
        PathManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = PathManager::resolve("tests/scenes/directlight_2.tnki").unwrap();

        let ref_value = 0.02292;

        let test_scenes = SceneParser::parse_multi_scene_from_file(filename);

        for scene in test_scenes {
            let sample_count = 10000;
            let mut sampler = scene.sampler.clone();

            let integrator = match &scene.integrator {
                Integrator::Sampling(integrator) => integrator,
                Integrator::Mlt(_) => panic!("The test only supports sampling integrators"),
            };

            let mut ttest = TTest::new(0.05);
            for _ in 0..sample_count {
                let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

                let (mut ray, _) = scene
                    .sensor
                    .sample_ray(Point2f::from(pixel_pos), &mut sampler);

                let radiance_estimate = integrator.sample(&mut ray, &scene, &mut sampler);
                ttest.add_value(radiance_estimate[0] as f64);
                ttest.add_value(radiance_estimate[1] as f64);
                ttest.add_value(radiance_estimate[2] as f64);
            }
            let result = ttest.one_sample_ttest(ref_value);

            println!("{} : {}", scene.name, result.clone().unwrap());
            assert!(result.is_ok());
        }
    }

    /// The following tests make use of the derivation described in Arvo's thesis (equations 3.1 to 3.3)
    /// to statistically test and compare the analytical integration of a diffuse bsdf  
    /// illuminated by an area light against the different integrators used in Taranaki.
    #[test]
    fn directlight3() {
        PathManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = PathManager::resolve("tests/scenes/directlight_3.tnki").unwrap();

        let ref_value = 0.0534198;

        let test_scenes = SceneParser::parse_multi_scene_from_file(filename);

        for scene in test_scenes {
            let sample_count = 10000;
            let mut sampler = scene.sampler.clone();

            let integrator = match &scene.integrator {
                Integrator::Sampling(integrator) => integrator,
                Integrator::Mlt(_) => panic!("The test only supports sampling integrators"),
            };

            let mut ttest = TTest::new(0.05);
            for _ in 0..sample_count {
                let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

                let (mut ray, _) = scene
                    .sensor
                    .sample_ray(Point2f::from(pixel_pos), &mut sampler);

                let radiance_estimate = integrator.sample(&mut ray, &scene, &mut sampler);
                ttest.add_value(radiance_estimate[0] as f64);
                ttest.add_value(radiance_estimate[1] as f64);
                ttest.add_value(radiance_estimate[2] as f64);
            }
            let result = ttest.one_sample_ttest(ref_value);

            println!("{} : {}", scene.name, result.clone().unwrap());
            assert!(result.is_ok());
        }
    }

    /// The following tests make use of the derivation described in Arvo's thesis (equations 3.1 to 3.3)
    /// to statistically test and compare the analytical integration of a diffuse bsdf  
    /// illuminated by an area light against the different integrators used in Taranaki.
    #[test]
    fn directlight4() {
        PathManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = PathManager::resolve("tests/scenes/directlight_4.tnki").unwrap();

        let ref_value = 0.0205314;

        let test_scenes = SceneParser::parse_multi_scene_from_file(filename);

        for scene in test_scenes {
            let sample_count = 10000;
            let mut sampler = scene.sampler.clone();

            let integrator = match &scene.integrator {
                Integrator::Sampling(integrator) => integrator,
                Integrator::Mlt(_) => panic!("The test only supports sampling integrators"),
            };

            let mut ttest = TTest::new(0.05);
            for _ in 0..sample_count {
                let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

                let (mut ray, _) = scene
                    .sensor
                    .sample_ray(Point2f::from(pixel_pos), &mut sampler);

                let radiance_estimate = integrator.sample(&mut ray, &scene, &mut sampler);
                ttest.add_value(radiance_estimate[0] as f64);
                ttest.add_value(radiance_estimate[1] as f64);
                ttest.add_value(radiance_estimate[2] as f64);
            }
            let result = ttest.one_sample_ttest(ref_value);

            println!("{} : {}", scene.name, result.clone().unwrap());
            assert!(result.is_ok());
        }
    }

    /// The following tests make use of the derivation described in Arvo's thesis (equations 3.1 to 3.3)
    /// to statistically test and compare the analytical integration of a diffuse bsdf  
    /// illuminated by an area light against the different integrators used in Taranaki.
    #[test]
    fn directlight5() {
        PathManager::add_path(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let filename = PathManager::resolve("tests/scenes/directlight_5.tnki").unwrap();

        let ref_value = 0.26174;

        let test_scenes = SceneParser::parse_multi_scene_from_file(filename);

        for scene in test_scenes {
            let sample_count = 10000;
            let mut sampler = scene.sampler.clone();

            let integrator = match &scene.integrator {
                Integrator::Sampling(integrator) => integrator,
                Integrator::Mlt(_) => panic!("The test only supports sampling integrators"),
            };

            let mut ttest = TTest::new(0.05);
            for _ in 0..sample_count {
                let pixel_pos = Point2f::new(0.0, 0.0) + sampler.next_2d();

                let (mut ray, _) = scene
                    .sensor
                    .sample_ray(Point2f::from(pixel_pos), &mut sampler);

                let radiance_estimate = integrator.sample(&mut ray, &scene, &mut sampler);
                ttest.add_value(radiance_estimate[0] as f64);
                ttest.add_value(radiance_estimate[1] as f64);
                ttest.add_value(radiance_estimate[2] as f64);
            }
            let result = ttest.one_sample_ttest(ref_value);

            println!("{} : {}", scene.name, result.clone().unwrap());
            assert!(result.is_ok());
        }
    }
}
