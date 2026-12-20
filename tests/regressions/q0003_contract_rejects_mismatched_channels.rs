//! Review finding R03: the contract must catch backends that validate only `r.len()`
//! and backends that list the same display twice.

use ezeyes_core::testing::contract;
use ezeyes_core::{Error, Gamma, Ramp};

/// Faulty backend: checks only the red channel; optionally reports duplicate ids.
struct RedOnly {
    dup: bool,
}

impl Gamma for RedOnly {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        Ok(if self.dup { vec![1, 1] } else { vec![1] })
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        if id != 1 {
            return Err(Error::NoDisplay);
        }
        if ramp.r().len() == 4 {
            Ok(())
        } else {
            Err(Error::BadRamp)
        }
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        if id == 1 {
            Ok(())
        } else {
            Err(Error::NoDisplay)
        }
    }
}

#[test]
fn rejects_red_only_validation() {
    let err = contract(&mut RedOnly { dup: false }, 4).err();
    assert_eq!(err.as_deref(), Some("ragged channels must yield BadRamp"));
}

#[test]
fn rejects_duplicate_display_ids() {
    let err = contract(&mut RedOnly { dup: true }, 4).err();
    assert_eq!(err.as_deref(), Some("displays() returned duplicate ids"));
}
