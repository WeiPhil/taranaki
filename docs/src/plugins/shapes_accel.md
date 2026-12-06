# Shapes (`[[accel.shapes]]`) & Acceleration Structures (`[accel]`)

Scene geometry in Taranaki is stored inside the top-level `[accel]` spatial acceleration structure, which contains an array of `[[accel.shapes]]` tables.

---

## Acceleration Structures (`[accel]`)

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`bvh`](#bvh) | `Bvh` | 12-bucket Surface Area Heuristic (SAH) Bounding Volume Hierarchy |
| [`kdtree`](#kdtree) | `KdTree` | Surface Area Heuristic (SAH) 3D kd-tree |
| [`plain`](#plain) | `Plain` | Unaccelerated \\(O(N)\\) linear loop baseline |

### Bounding Volume Hierarchy (`bvh`) <span class="plugin-badge">type = "bvh"</span> {#bvh}

Partitions scene primitives (mesh triangles, analytic shapes, instances, and nested aggregates) into a binary tree of axis-aligned bounding boxes (`Bbox3f`) using a **12-bucket Surface Area Heuristic (SAH)** builder (`core/src/accel/bvh.rs`). The hierarchy is flattened into a compact depth-first linear array of `BvhNode` records and traversed front-to-back using the sign of `ray.dir[axis]` on a fixed 64-entry stack without heap allocations.

### SAH kd-Tree (`kdtree`) <span class="plugin-badge">type = "kdtree"</span> {#kdtree}

Constructs a spatial subdivision kd-tree (`core/src/accel/kdtree.rs`) evaluating axis-aligned split planes via the Surface Area Heuristic (`intersection_cost = 80`, `traversal_cost = 1`, `empty_bonus = 0.5`).

### Linear Baseline (`plain`) <span class="plugin-badge">type = "plain"</span> {#plain}

Tests every primitive sequentially in \\(O(N)\\) time. Useful for debugging, unit-testing acceleration structures, or scenes with only a handful of analytic primitives.

```toml
[accel]
type = "bvh" # or "kdtree" or "plain"
```

---

## Shapes (`[[accel.shapes]]`)

### Overview of Available Shape Plugins

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`obj`](#obj) | `TriangleMesh` | Wavefront `.obj` triangle mesh |
| [`sphere`](#sphere) | `Sphere` | Analytic sphere |
| [`rectangle`](#rectangle) | `Rectangle` | Analytic XZ-plane quad (\\([-1, 1] \times \\{0\\} \times [-1, 1]\\) in local space) |
| [`cube`](#cube) | `Cube` | Analytic axis-aligned unit cube (\\([-1, 1]^3\\) in local space) |
| [`aggregate`](#aggregate) | `Aggregate` | Instanced shape group with its own internal acceleration structure |
| [`instance`](#instance) | `Instance` | Transformed instance of an `aggregate` with an optional BSDF override |

---

### Wavefront OBJ Triangle Mesh (`obj`) <span class="plugin-badge">type = "obj"</span> {#obj}

Loads a Wavefront `.obj` triangle mesh from `filename` (resolved relative to the `.tnki` scene file directory). Computes smooth vertex normals when present in the `.obj` file unless `geometric_normals = true` is set.

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `filename` | `PathBuf` | `""` | Path to the `.obj` file (relative to the `.tnki` file or absolute) |
| `geometric_normals` | `bool` | `false` | Force flat per-triangle face normals instead of interpolated vertex normals |
| `to_world` | `Transform3Config` | Identity | Object-to-world transform chain |
| `bsdf` | `BsdfConfig` | `diffuse` | Surface BSDF |
| `emitter` | `Option<EmitterConfig>` | `None` | Optional area/collimated emitter attached to the mesh |
| `medium` | `Option<MediumConfig>` | `None` | Optional interior participating medium |
| `name` | `String` | `""` | Optional display name in the GUI scene tree |

```toml
[[accel.shapes]]
type = "obj"
filename = "meshes/prism.obj"
geometric_normals = true
to_world = [{ type = "translation", translate = [0.0, 0.5, 0.0] }]

[accel.shapes.bsdf]
type = "sellmeier"
material = "bk7"
```

---

### Sphere (`sphere`) <span class="plugin-badge">type = "sphere"</span> {#sphere}

Analytic sphere with exact quadratic ray intersection and uniform solid-angle / area sampling.

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `center` | `[Float; 3]` | `[0.0, 0.0, 0.0]` | Sphere center in local space |
| `radius` | `Float` | `1.0` | Sphere radius |
| `to_world` | `Transform3Config` | Identity | Object-to-world transform chain |
| `bsdf` | `BsdfConfig` | `diffuse` | Surface BSDF |
| `emitter` | `Option<EmitterConfig>` | `None` | Optional area emitter attached to the sphere |
| `medium` | `Option<MediumConfig>` | `None` | Optional interior participating medium |

```toml
[[accel.shapes]]
type = "sphere"
center = [0.0, 1.0, 0.0]
radius = 0.75

[accel.shapes.bsdf]
type = "roughconductor"
eta = "Au"
kappa = "Au"
alpha = 0.05
```

---

### Rectangle (`rectangle`) <span class="plugin-badge">type = "rectangle"</span> {#rectangle}

Analytic quad spanning \\([-1, 1] \times \\{0\\} \times [-1, 1]\\) on the local \\(XZ\\) plane with default surface normal \\(\mathbf{n} = (0, +1, 0)\\) and UV coordinates \\((u, v) \in [0, 1]^2\\). Ideal for floors, walls, and planar area or collimated slit light sources.

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `to_world` | `Transform3Config` | Identity | Object-to-world transform chain |
| `bsdf` | `BsdfConfig` | `diffuse` | Surface BSDF |
| `emitter` | `Option<EmitterConfig>` | `None` | Optional area or collimated emitter |
| `name` | `String` | `""` | Optional display name |

---

### Cube (`cube`) <span class="plugin-badge">type = "cube"</span> {#cube}

Analytic box spanning \\([-1, 1]^3\\) in local space, transformed by `to_world`. Supports interior participating `medium` definitions (e.g., homogeneous fog/smoke boxes).

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `to_world` | `Transform3Config` | Identity | Object-to-world transform chain |
| `bsdf` | `BsdfConfig` | `diffuse` | Surface BSDF (`null` for invisible medium bounds) |
| `emitter` | `Option<EmitterConfig>` | `None` | Optional area emitter |
| `medium` | `Option<MediumConfig>` | `None` | Optional interior participating medium |

---

### Aggregate (`aggregate`) & Instance (`instance`) {#aggregate} {#instance}

Allows instancing a complex sub-scene or high-polygon mesh multiple times with distinct `to_world` transforms and optional per-instance `bsdf` overrides without duplicating geometry in memory:

```toml
[[accel.shapes]]
type = "aggregate"
name = "statue_group"

[accel.shapes.accel]
type = "bvh"

[[accel.shapes.accel.shapes]]
type = "obj"
filename = "meshes/bunny.obj"

[[accel.shapes.instances]]
to_world = [{ type = "translation", translate = [-1.5, 0.0, 0.0] }]

[[accel.shapes.instances]]
to_world = [{ type = "translation", translate = [1.5, 0.0, 0.0] }]
```
