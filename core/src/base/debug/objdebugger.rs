use std::{
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use crate::base::{
    bbox::Bbox3f,
    vector::{Point3f, Vector2i, Vector3i},
    Int,
};

use lazy_static::lazy_static;
use spin::RwLock;

lazy_static! {
    pub static ref OBJ_DEBUGGER: RwLock<ObjDebugger> = RwLock::new(ObjDebugger::new());
}

pub struct ObjDebugger {
    vertices: Vec<Point3f>,
    lines: Vec<Vector2i>,
    faces: Vec<Vector3i>,
    _faces_offset: usize,
    _lines_offset: usize,
    _vertices_offset: usize,
    _object_offset: usize,
    _filename: Option<PathBuf>,
}

impl ObjDebugger {
    fn new() -> ObjDebugger {
        ObjDebugger {
            vertices: Vec::new(),
            lines: Vec::new(),
            faces: Vec::new(),
            _faces_offset: 0,
            _lines_offset: 0,
            _vertices_offset: 0,
            _object_offset: 0,
            _filename: None,
        }
    }

    // TODO : append to an existing file
    // pub fn append_from<P:AsRef<Path>>(filename: P) -> ObjDebugger {
    //     let file = File::open(filename).expect("Unable to read file");
    //     let reader = BufReader::new(file);

    //     let mut faces_offset = 0;
    //     let mut lines_offset = 0;
    //     let mut vertices_offset = 0;
    //     let mut object_offset = 0;

    //     for line in reader.lines() {
    //         let line = line.expect("Could not read line");

    //         if line.starts_with("v") {
    //             vertices_offset += 1;
    //         }
    //         if line.starts_with("l") {
    //             lines_offset += 1;
    //         }
    //         if line.starts_with("f") {
    //             faces_offset += 1;
    //         }
    //         if line.starts_with("o") {
    //             object_offset += 1;
    //         }
    //     }

    //     ObjDebugger {
    //         vertices: Vec::new(),
    //         lines: Vec::new(),
    //         faces: Vec::new(),
    //         faces_offset,
    //         lines_offset,
    //         vertices_offset,
    //         object_offset,
    //         filename: None,
    //     }
    // }

    pub fn add_line(&mut self, p0: Point3f, p1: Point3f) {
        self.vertices.push(p0);
        self.vertices.push(p1);
        let idx = self.vertices.len() as Int;
        self.lines.push(Vector2i::new(idx, idx - 1));
    }

    // Wireframe bbox for now, add option for faces
    pub fn add_bbox(&mut self, bbox: &Bbox3f) {
        let min = bbox.min;
        let max = bbox.max;

        let p000 = Point3f::new(min.x, min.y, min.z);
        let p100 = Point3f::new(max.x, min.y, min.z);
        let p010 = Point3f::new(min.x, max.y, min.z);
        let p110 = Point3f::new(max.x, max.y, min.z);
        let p001 = Point3f::new(min.x, min.y, max.z);
        let p101 = Point3f::new(max.x, min.y, max.z);
        let p011 = Point3f::new(min.x, max.y, max.z);
        let p111 = Point3f::new(max.x, max.y, max.z);
        self.vertices.push(p000); // 7
        self.vertices.push(p100); // 6
        self.vertices.push(p010); // 5
        self.vertices.push(p110); // 4
        self.vertices.push(p001); // 3
        self.vertices.push(p101); // 2
        self.vertices.push(p011); // 1
        self.vertices.push(p111); // 0
        let idx = self.vertices.len() as Int;
        self.lines.push(Vector2i::new(idx - 7, idx - 6));
        self.lines.push(Vector2i::new(idx - 6, idx - 4));
        self.lines.push(Vector2i::new(idx - 4, idx - 5));
        self.lines.push(Vector2i::new(idx - 5, idx - 7));
        self.lines.push(Vector2i::new(idx - 3, idx - 2));
        self.lines.push(Vector2i::new(idx - 2, idx));
        self.lines.push(Vector2i::new(idx, idx - 1));
        self.lines.push(Vector2i::new(idx - 1, idx - 3));
        self.lines.push(Vector2i::new(idx - 7, idx - 3));
        self.lines.push(Vector2i::new(idx - 6, idx - 2));
        self.lines.push(Vector2i::new(idx - 5, idx - 1));
        self.lines.push(Vector2i::new(idx - 4, idx));
    }

    pub fn add_face(&mut self, p0: Point3f, p1: Point3f, p2: Point3f) {
        self.vertices.push(p0);
        self.vertices.push(p1);
        self.vertices.push(p2);
        let idx = self.vertices.len() as Int;
        self.faces.push(Vector3i::new(idx, idx - 1, idx - 2));
    }

    pub fn add_quad(&mut self, p0: Point3f, p1: Point3f, p2: Point3f, p3: Point3f) {
        self.vertices.push(p0);
        self.vertices.push(p1);
        self.vertices.push(p2);
        self.vertices.push(p3);
        let idx = self.vertices.len() as Int;
        self.faces.push(Vector3i::new(idx - 1, idx, idx - 2));
        self.faces.push(Vector3i::new(idx - 1, idx - 3, idx));
    }

    pub fn write(&mut self, filename: &Path) -> std::io::Result<()> {
        debug!("Writing {:?} to disk", filename);

        let file = File::create(filename)
            .unwrap_or_else(|_| panic!("Unable to create file for {:?}", filename));
        let mut file_writer = BufWriter::new(file);

        file_writer.write_all(b"# Debug obj output from Taranaki\n")?;
        file_writer.write_fmt(format_args!("o {:?}\n", filename.file_stem().unwrap()))?;

        for idx in 0..self.vertices.len() {
            file_writer.write_fmt(format_args!(
                "v {} {} {}\n",
                self.vertices[idx].x, self.vertices[idx].y, self.vertices[idx].z
            ))?;
        }

        file_writer.write_all(b"s off\n")?;

        for idx in 0..self.lines.len() {
            file_writer.write_fmt(format_args!(
                "l {} {} \n",
                self.lines[idx].x, self.lines[idx].y
            ))?;
        }

        for idx in 0..self.faces.len() {
            file_writer.write_fmt(format_args!(
                "f {} {} {}\n",
                self.faces[idx].x, self.faces[idx].y, self.faces[idx].z
            ))?;
        }
        file_writer.write_all(b"\n")?;

        Ok(())
    }
}

#[test]
fn write_simple_obj_non_static() {
    let mut obj_debugger = ObjDebugger::new();

    obj_debugger.add_bbox(&Bbox3f::new(
        Point3f::new(-1.0, -1.0, -1.0),
        Point3f::new(1.0, 1.0, 1.0),
    ));

    let path = std::env::temp_dir().join("taranaki_test_obj_non_static.obj");
    assert!(obj_debugger.write(&path).is_ok());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn write_simple_obj_static() {
    {
        let mut obj_debugger = OBJ_DEBUGGER.write();
        obj_debugger.add_bbox(&Bbox3f::new(
            Point3f::new(-1.0, -1.0, -1.0),
            Point3f::new(1.0, 1.0, 1.0),
        ));
    }

    let mut obj_debugger = OBJ_DEBUGGER.write();

    obj_debugger.add_bbox(&Bbox3f::new(
        Point3f::new(-0.5, -0.5, -0.5),
        Point3f::new(1.0, 1.0, 1.0),
    ));

    let path = std::env::temp_dir().join("taranaki_test_obj_static.obj");
    assert!(obj_debugger.write(&path).is_ok());
    std::fs::remove_file(&path).unwrap();
}
