use crate::process::*;
use std::{collections::HashMap, hash::Hash};
use std::path::{Path, PathBuf};

type PID = libc::pid_t;
type AREA_ID = i64;

struct Area
{
    aId : AREA_ID,
    capacity : usize,
    process : Option<Process>
}

impl Area
{
    pub fn create() -> Self {
        return Area { 
            aId: -1, 
            capacity: 0, 
            process: Process::spawn(PathBuf::new(), "")
        }
    }

    pub fn init(&mut self, top_id : AREA_ID) {
        self.aId = top_id;
    }

    pub fn set_capacity(&mut self, _capa : usize) {
        self.capacity = _capa;
    }

    pub fn set_process(&mut self, _process : Process) {
        self.process = _process;
    }
}

pub struct Container
{
    areas : HashMap<AREA_ID, Area>,
    top_id : AREA_ID
}

impl Container {

    pub fn create() -> Self {
        return Container {
                areas: HashMap::new(),
                top_id: 0 
            }
    }

    pub fn allocate_area(&mut self, requested: usize) -> Option<AREA_ID> {

        return Option::None
    }
    
    pub fn resize_area(&mut self, id: AREA_ID, new_capacity: usize) -> bool {

        return false;
    }


}

