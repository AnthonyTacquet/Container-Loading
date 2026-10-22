struct Discharge {
    // is always 4x2
    id: i32,
    bl_coords: i32,
}

impl Discharge {
    fn new(id: i32, bl_coords: i32) -> Self {
        Discharge { id, bl_coords }
    }
}