use globals::map::storage::StorageUnit;
use globals::map::crossing::Crossing;
use globals::map::dispatch::Dispatch;

use std::collections::HashMap;
use crate::globals;

struct Mapping {
    storages: HashMap<i32, StorageUnit>,
    crossings: HashMap<i32, Crossing>,
    dispatches: HashMap<i32, Dispatch>,
}