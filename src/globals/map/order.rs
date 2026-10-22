pub enum Order {
    Unload { discharge: i32, container: i32, storage: i32 },
    Load { discharge: i32, container: i32 },
}