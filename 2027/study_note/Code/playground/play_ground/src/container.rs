use crate::process::*;
use std::{collections::HashMap, hash::Hash};

type PID = libc::pid_t;
type AREA_ID = i64;

struct Area
{
    aId : AREA_ID,
    pId : PID,
    capacity : usize,
    process : Process
}

impl Area
{

}

pub struct Container
{
    areas : HashMap<AREA_ID, Area>
}

