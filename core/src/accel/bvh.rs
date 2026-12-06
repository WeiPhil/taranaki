use super::*;
use crate::{
    base::{
        bbox::Bbox3f,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        vector::Point3f,
        ScalarFloat,
    },
    gen_struct_config,
    shapes::{PrimIdx as InternalPrimIdx, Shape, ShapeConfig, ShapeInterface},
};
use std::{fmt::Debug, time::Instant};

const NUM_BUCKETS: usize = 12;
const MAX_PRIMS_IN_NODE: usize = 4;
const TRAVERSAL_COST: ScalarFloat = 1.0;
const ITS_COST: ScalarFloat = 8.0;

type BvhPrimId = usize;
pub type BvhShapeIdx = usize;

#[derive(Clone)]
struct BvhPrimitiveInfo {
    prim_id: BvhPrimId,
    bbox: Bbox3f,
    centroid: Point3f,
}

#[derive(Clone)]
struct BucketInfo {
    count: usize,
    bbox: Bbox3f,
}

impl Default for BucketInfo {
    fn default() -> Self {
        BucketInfo {
            count: 0,
            bbox: Bbox3f::empty(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct BvhNode {
    bbox: Bbox3f,
    /// For leaf nodes: offset into `ordered_prims`. For interior nodes: index of the second child.
    offset: usize,
    /// Number of primitives (0 for interior nodes, > 0 for leaf nodes).
    n_primitives: u16,
    /// Split axis (0 = X, 1 = Y, 2 = Z) for interior nodes.
    axis: u8,
}

impl Default for BvhNode {
    fn default() -> Self {
        BvhNode {
            bbox: Bbox3f::empty(),
            offset: 0,
            n_primitives: 0,
            axis: 0,
        }
    }
}

impl BvhNode {
    #[inline(always)]
    fn init_leaf(&mut self, first: usize, n: usize, bbox: Bbox3f) {
        self.bbox = bbox;
        self.offset = first;
        self.n_primitives = n as u16;
        self.axis = 0;
    }

    #[inline(always)]
    fn init_interior(&mut self, axis: usize, right_child_idx: usize, bbox: Bbox3f) {
        self.bbox = bbox;
        self.offset = right_child_idx;
        self.n_primitives = 0;
        self.axis = axis as u8;
    }

    #[inline(always)]
    fn is_leaf(&self) -> bool {
        self.n_primitives > 0
    }
}

/// A Bounding Volume Hierarchy (BVH) acceleration data-structure using the Surface Area Heuristic (SAH).
#[derive(Clone)]
pub struct Bvh {
    shapes: Vec<ShapeKey>,
    shape_offsets: Vec<usize>,
    ordered_prims: Vec<BvhPrimId>,
    nodes: Vec<BvhNode>,
    bbox: Bbox3f,
    valid: bool,
    config_id: TnkiConfigId,
}

impl Debug for Bvh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bvh")
            .field("num_shapes", &self.shapes.len())
            .field("num_prims", &self.ordered_prims.len())
            .field("num_nodes", &self.nodes.len())
            .field("bbox", &self.bbox)
            .finish()
    }
}

gen_struct_config!(BvhConfig for Bvh, {
    shapes: Vec<ShapeConfig> = Vec::new(),
    #[serde(skip)]
    shape_creation : Option<ShapeConfig> = None,
});

impl From<BvhConfig> for Bvh {
    fn from(config: BvhConfig) -> Bvh {
        let config_id = config.id();

        Bvh {
            shapes: Vec::new(),
            shape_offsets: vec![0],
            ordered_prims: Vec::new(),
            nodes: Vec::new(),
            bbox: Bbox3f::empty(),
            valid: false,
            config_id,
        }
    }
}

impl Bvh {
    #[inline(always)]
    fn get_shape_idx(&self, prim_id: BvhPrimId) -> (BvhShapeIdx, InternalPrimIdx) {
        let shape_idx = self.shape_offsets.partition_point(|&x| x < (prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        (shape_idx, prim_idx)
    }

    fn bbox_prim_id(&self, prim_id: BvhPrimId, shape_map: &ShapeMap) -> Bbox3f {
        let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);
        let shape = &shape_map[self.shapes[shape_idx]];
        match shape {
            Shape::Instance(instance) => instance.bbox_instance(0.0, 0.0, shape_map),
            _ => shape.bbox(prim_idx, 0.0, 0.0),
        }
    }

    #[inline(always)]
    fn shape_ray_intersect<'a, 'b>(
        &'a self,
        shape_idx: usize,
        prim_idx: usize,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord<'a>> {
        let shape = scene.shape(self.shapes[shape_idx]);
        shape.ray_intersect(prim_idx, ray, scene)
    }

    #[inline(always)]
    fn shape_shadow_ray_intersect<'a, 'b>(
        &'a self,
        shape_idx: usize,
        prim_idx: usize,
        ray: &'b ShadowRay,
        scene: &'a Scene,
    ) -> bool {
        let shape = scene.shape(self.shapes[shape_idx]);
        shape.shadow_ray_intersect(prim_idx, ray, scene)
    }

    fn build_recursive(&mut self, prim_info: &mut [BvhPrimitiveInfo]) -> usize {
        let node_idx = self.nodes.len();
        self.nodes.push(BvhNode::default());

        let mut bounds = Bbox3f::empty();
        for p in prim_info.iter() {
            bounds.expand_mut(&p.bbox);
        }

        let n_primitives = prim_info.len();
        if n_primitives == 1 {
            let first_prim_offset = self.ordered_prims.len();
            self.ordered_prims.push(prim_info[0].prim_id);
            self.nodes[node_idx].init_leaf(first_prim_offset, 1, bounds);
            return node_idx;
        }

        let mut centroid_bounds = Bbox3f::empty();
        for p in prim_info.iter() {
            centroid_bounds.expand_with(&p.centroid);
        }
        let dim = centroid_bounds.extent().imax();

        // If all centroids coincide along the largest axis, create a leaf (or split evenly if too large)
        if centroid_bounds.max[dim] == centroid_bounds.min[dim] {
            if n_primitives <= 16 {
                let first_prim_offset = self.ordered_prims.len();
                for p in prim_info.iter() {
                    self.ordered_prims.push(p.prim_id);
                }
                self.nodes[node_idx].init_leaf(first_prim_offset, n_primitives, bounds);
                return node_idx;
            } else {
                let mid = n_primitives / 2;
                let (left, right) = prim_info.split_at_mut(mid);
                self.build_recursive(left);
                let right_child_idx = self.build_recursive(right);
                self.nodes[node_idx].init_interior(dim, right_child_idx, bounds);
                return node_idx;
            }
        }

        let mid = if n_primitives <= 2 {
            let mid = n_primitives / 2;
            prim_info.select_nth_unstable_by(mid, |a, b| {
                a.centroid[dim]
                    .partial_cmp(&b.centroid[dim])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            mid
        } else {
            let mut buckets: [BucketInfo; NUM_BUCKETS] = std::array::from_fn(|_| BucketInfo::default());
            let extent_dim = centroid_bounds.max[dim] - centroid_bounds.min[dim];
            for p in prim_info.iter() {
                let rel = (p.centroid[dim] - centroid_bounds.min[dim]) / extent_dim;
                let b = ((NUM_BUCKETS as ScalarFloat * rel) as usize).min(NUM_BUCKETS - 1);
                buckets[b].count += 1;
                buckets[b].bbox.expand_mut(&p.bbox);
            }

            let mut min_cost = ScalarFloat::MAX;
            let mut min_cost_split_bucket = 0;
            let total_area = bounds.surface_area().max(1e-12);

            for i in 0..(NUM_BUCKETS - 1) {
                let mut b0 = Bbox3f::empty();
                let mut b1 = Bbox3f::empty();
                let mut count0 = 0;
                let mut count1 = 0;

                for b in &buckets[0..=i] {
                    if b.count > 0 {
                        b0.expand_mut(&b.bbox);
                        count0 += b.count;
                    }
                }
                for b in &buckets[(i + 1)..NUM_BUCKETS] {
                    if b.count > 0 {
                        b1.expand_mut(&b.bbox);
                        count1 += b.count;
                    }
                }

                if count0 == 0 || count1 == 0 {
                    continue;
                }

                let cost = TRAVERSAL_COST
                    + ITS_COST
                        * (count0 as ScalarFloat * b0.surface_area()
                            + count1 as ScalarFloat * b1.surface_area())
                        / total_area;
                if cost < min_cost {
                    min_cost = cost;
                    min_cost_split_bucket = i;
                }
            }

            let leaf_cost = ITS_COST * n_primitives as ScalarFloat;
            if n_primitives > MAX_PRIMS_IN_NODE || min_cost < leaf_cost {
                // Partition in-place around min_cost_split_bucket
                let mut left = 0;
                let mut right = n_primitives;
                while left < right {
                    let rel =
                        (prim_info[left].centroid[dim] - centroid_bounds.min[dim]) / extent_dim;
                    let b = ((NUM_BUCKETS as ScalarFloat * rel) as usize).min(NUM_BUCKETS - 1);
                    if b <= min_cost_split_bucket {
                        left += 1;
                    } else {
                        right -= 1;
                        prim_info.swap(left, right);
                    }
                }
                if left == 0 || left == n_primitives {
                    let mid = n_primitives / 2;
                    prim_info.select_nth_unstable_by(mid, |a, b| {
                        a.centroid[dim]
                            .partial_cmp(&b.centroid[dim])
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                    mid
                } else {
                    left
                }
            } else {
                let first_prim_offset = self.ordered_prims.len();
                for p in prim_info.iter() {
                    self.ordered_prims.push(p.prim_id);
                }
                self.nodes[node_idx].init_leaf(first_prim_offset, n_primitives, bounds);
                return node_idx;
            }
        };

        let (left_slice, right_slice) = prim_info.split_at_mut(mid);
        self.build_recursive(left_slice);
        let right_child_idx = self.build_recursive(right_slice);
        self.nodes[node_idx].init_interior(dim, right_child_idx, bounds);
        node_idx
    }
}

impl ShapeAccelInterface for Bvh {
    fn set_shapes(&mut self, shapes: Vec<ShapeKey>) {
        self.shapes = shapes;
        self.valid = false;
    }

    fn remove_shape(&mut self, shape: ShapeKey) {
        self.shapes.retain(|&key| key != shape);
        self.valid = false;
    }

    fn remove_shapes(&mut self) -> Vec<ShapeKey> {
        self.valid = false;
        self.shapes.drain(..).collect()
    }

    fn add_shape(&mut self, shape: ShapeKey) {
        self.shapes.push(shape);
        self.valid = false;
    }

    fn shapes(&self) -> &Vec<ShapeKey> {
        &self.shapes
    }

    fn bbox(&self) -> &Bbox3f {
        &self.bbox
    }

    fn build(&mut self, shape_map: &ShapeMap) {
        self.nodes.clear();
        self.ordered_prims.clear();
        self.bbox = Bbox3f::empty();
        self.shape_offsets.clear();
        self.shape_offsets.push(0);

        for &shape_key in &self.shapes {
            let shape = &shape_map[shape_key];
            let num_prim_before = *self.shape_offsets.last().unwrap();
            let num_prim_after = num_prim_before + shape.stored_prim_num();
            self.shape_offsets.push(num_prim_after);
        }

        let num_primitives = *self.shape_offsets.last().unwrap();
        debug!(
            "Building a SAH BVH containing {} primitives from {} shapes...",
            num_primitives,
            self.shapes.len()
        );
        if self.shapes.is_empty() || num_primitives == 0 {
            warn!("Can't build an empty acceleration data-structure!");
            return;
        }

        let build_time = Instant::now();
        let mut prim_info = Vec::with_capacity(num_primitives);
        for prim_id in 0..num_primitives {
            let bbox = self.bbox_prim_id(prim_id, shape_map);
            let centroid = Point3f::from((bbox.min.coords + bbox.max.coords) * 0.5);
            self.bbox.expand_mut(&bbox);
            prim_info.push(BvhPrimitiveInfo {
                prim_id,
                bbox,
                centroid,
            });
        }

        self.ordered_prims.reserve(num_primitives);
        self.nodes.reserve(2 * num_primitives);
        self.build_recursive(&mut prim_info);

        let elapsed_ms = build_time.elapsed().as_millis();
        debug!(
            "BVH built ({} nodes) in {}ms",
            self.nodes.len(),
            elapsed_ms
        );
        self.valid = true;
    }

    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray, scene: &'a Scene) -> Option<ItsRecord<'a>> {
        if self.nodes.is_empty() {
            return None;
        }

        let mut ray = ray.clone();
        let mut hit = None;
        let mut nodes_to_visit = [0usize; 64];
        let mut to_visit_offset = 0usize;
        let mut current_node_idx = 0usize;

        loop {
            let node = &self.nodes[current_node_idx];
            if node.bbox.ray_intersect(&ray).is_some() {
                if node.is_leaf() {
                    let start = node.offset;
                    let end = start + node.n_primitives as usize;
                    for &prim_id in &self.ordered_prims[start..end] {
                        let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);
                        if let Some(its) =
                            self.shape_ray_intersect(shape_idx, prim_idx, &ray, scene)
                        {
                            ray.max_t = its.t;
                            hit = Some(its);
                        }
                    }
                    if to_visit_offset == 0 {
                        break;
                    }
                    to_visit_offset -= 1;
                    current_node_idx = nodes_to_visit[to_visit_offset];
                } else {
                    let axis = node.axis as usize;
                    if ray.dir[axis] < 0.0 {
                        nodes_to_visit[to_visit_offset] = current_node_idx + 1;
                        to_visit_offset += 1;
                        current_node_idx = node.offset;
                    } else {
                        nodes_to_visit[to_visit_offset] = node.offset;
                        to_visit_offset += 1;
                        current_node_idx += 1;
                    }
                }
            } else {
                if to_visit_offset == 0 {
                    break;
                }
                to_visit_offset -= 1;
                current_node_idx = nodes_to_visit[to_visit_offset];
            }
        }

        hit
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay, scene: &Scene) -> bool {
        if self.nodes.is_empty() {
            return false;
        }

        let mut nodes_to_visit = [0usize; 64];
        let mut to_visit_offset = 0usize;
        let mut current_node_idx = 0usize;

        loop {
            let node = &self.nodes[current_node_idx];
            if node.bbox.shadow_ray_intersect(ray).is_some() {
                if node.is_leaf() {
                    let start = node.offset;
                    let end = start + node.n_primitives as usize;
                    for &prim_id in &self.ordered_prims[start..end] {
                        let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);
                        if self.shape_shadow_ray_intersect(shape_idx, prim_idx, ray, scene) {
                            return true;
                        }
                    }
                    if to_visit_offset == 0 {
                        break;
                    }
                    to_visit_offset -= 1;
                    current_node_idx = nodes_to_visit[to_visit_offset];
                } else {
                    let axis = node.axis as usize;
                    if ray.dir[axis] < 0.0 {
                        nodes_to_visit[to_visit_offset] = current_node_idx + 1;
                        to_visit_offset += 1;
                        current_node_idx = node.offset;
                    } else {
                        nodes_to_visit[to_visit_offset] = node.offset;
                        to_visit_offset += 1;
                        current_node_idx += 1;
                    }
                }
            } else {
                if to_visit_offset == 0 {
                    break;
                }
                to_visit_offset -= 1;
                current_node_idx = nodes_to_visit[to_visit_offset];
            }
        }

        false
    }

    fn valid(&self) -> bool {
        self.valid
    }

    fn invalidate(&mut self) {
        self.valid = false;
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<BvhConfig> for Bvh {}

    impl ConfigurableUi for BvhConfig {
        fn configurable_ui(
            &mut self,
            _ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            false
        }
    }
}

#[test]
fn bvh_ray_and_shadow_intersect_check() {
    use crate::{
        base::{
            ray::{Ray, ShadowRay},
            vector::Point3f,
        },
        samplers::{IndependentSampler, IndependentSamplerConfig, Sampler, SamplerInterface},
        scene::{Scene, SceneConfig},
    };
    use approx::abs_diff_eq;

    let make_scene = |accel_type: &str| -> Scene {
        let mut toml_str = format!(
            r#"
            name = "bvh_test"
            [integrator]
            type = "path"
            [sampler]
            type = "independent"
            [sensor]
            type = "perspective"
            [sensor.film]
            width = 16
            height = 16
            [sensor.film.filter]
            type = "mean"
            [accel]
            type = "{accel_type}"
            "#
        );
        for x in -2..=2 {
            for y in -2..=2 {
                toml_str.push_str(&format!(
                    r#"
                    [[accel.shapes]]
                    type = "sphere"
                    radius = 0.35
                    to_world = [{{ type = "translation", translate = [{}, {}, 0.0] }}]
                    [accel.shapes.bsdf]
                    type = "diffuse"
                    "#,
                    x as f32 * 1.1,
                    y as f32 * 1.1
                ));
            }
        }
        let cfg: SceneConfig = toml::from_str(&toml_str).unwrap();
        Scene::from(cfg)
    };

    let scene_bvh = make_scene("bvh");
    let scene_plain = make_scene("plain");
    let scene_kdtree = make_scene("kdtree");

    assert!(abs_diff_eq!(
        scene_bvh.bbox().min,
        scene_plain.bbox().min,
        epsilon = 1e-5
    ));
    assert!(abs_diff_eq!(
        scene_bvh.bbox().max,
        scene_plain.bbox().max,
        epsilon = 1e-5
    ));

    let mut sampler = Sampler::from(IndependentSampler::from(IndependentSamplerConfig::default()));

    for _ in 0..200 {
        let ox = (sampler.next() - 0.5) * 6.0;
        let oy = (sampler.next() - 0.5) * 6.0;
        let origin = Point3f::new(ox, oy, -4.0);
        let target = Point3f::new(
            (sampler.next() - 0.5) * 5.0,
            (sampler.next() - 0.5) * 5.0,
            0.0,
        );
        let dir = (target - origin).normalize();

        #[cfg(feature = "rgb")]
        let (ray_bvh, ray_plain, ray_kd) = (
            Ray::new(origin, dir, 0.0),
            Ray::new(origin, dir, 0.0),
            Ray::new(origin, dir, 0.0),
        );
        #[cfg(feature = "spectral")]
        let (ray_bvh, ray_plain, ray_kd) = {
            use crate::base::spectrum::{SampledWavelengths, SpectralPdf};
            let wl = SampledWavelengths::repeat(550.0);
            let pdf = SpectralPdf::repeat(1.0);
            (
                Ray::new(origin, dir, 0.0, wl.clone(), pdf),
                Ray::new(origin, dir, 0.0, wl.clone(), pdf),
                Ray::new(origin, dir, 0.0, wl, pdf),
            )
        };

        let hit_bvh = scene_bvh.ray_intersect(&ray_bvh);
        let hit_plain = scene_plain.ray_intersect(&ray_plain);
        let hit_kd = scene_kdtree.ray_intersect(&ray_kd);

        assert_eq!(hit_bvh.is_some(), hit_plain.is_some());
        assert_eq!(hit_bvh.is_some(), hit_kd.is_some());
        if let (Some(ib), Some(ip)) = (hit_bvh, hit_plain) {
            assert!(abs_diff_eq!(ib.t, ip.t, epsilon = 1e-4));
            assert!(abs_diff_eq!(ib.pos, ip.pos, epsilon = 1e-4));
        }

        let sray = ShadowRay::new(origin, dir, 10.0);
        assert_eq!(
            scene_bvh.shadow_ray_intersect(&sray),
            scene_plain.shadow_ray_intersect(&sray)
        );
    }
}
