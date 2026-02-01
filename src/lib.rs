#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]
extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use stylus_sdk::prelude::*;
use stylus_sdk::storage::StorageU256;
use stylus_sdk::alloy_primitives::U256;

#[storage]
#[entrypoint]
pub struct Counter{
  count: StorageU256,
}

#[public]
impl Counter {
  pub fn increment(&mut self) {
    let current = self.count.get();
    let new_value = current + U256::from(1);
    self.count.set(new_value);
  }

  pub fn get_count(&self) -> U256 {
    self.count.get()
  }

  pub fn reset(&mut self) {
    self.count.set(U256::from(0));
  }
} 
