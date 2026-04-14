#![no_std]

use soniclib_sys::ch_dev_t;

pub struct SonicSensor {
    state: ch_dev_t,
}

impl SonicSensor {
    pub fn new() -> Self {
        SonicSensor {
            state: unsafe { core::mem::zeroed() },
        }
    }
}
