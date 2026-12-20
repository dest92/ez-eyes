#![cfg(feature = "testing")]

use ezeyes_core::testing::{FakeClock, FakeGamma};
use ezeyes_core::{Engine, EngineError, Error, Gamma, Preset, Ramp};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

#[derive(Clone, Default)]
struct FaultState {
    displays_err: Option<Error>,
    apply_errs: BTreeMap<u32, Error>,
    restore_errs: BTreeMap<u32, Error>,
}

#[derive(Clone)]
struct FaultGamma {
    inner: Rc<RefCell<FakeGamma>>,
    faults: Rc<RefCell<FaultState>>,
}

impl FaultGamma {
    fn new(ids: &[u32], len: usize) -> Self {
        Self {
            inner: Rc::new(RefCell::new(FakeGamma::new(ids, len))),
            faults: Rc::new(RefCell::new(FaultState::default())),
        }
    }

    fn with_ramps(ramps: impl IntoIterator<Item = (u32, Ramp)>) -> Self {
        Self {
            inner: Rc::new(RefCell::new(FakeGamma::with_ramps(ramps))),
            faults: Rc::new(RefCell::new(FaultState::default())),
        }
    }
}

impl Gamma for FaultGamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        if let Some(err) = self.faults.borrow().displays_err {
            return Err(err);
        }
        self.inner.borrow_mut().displays()
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        if let Some(err) = self.faults.borrow_mut().apply_errs.remove(&id) {
            return Err(err);
        }
        self.inner.borrow_mut().apply(id, ramp)
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        if let Some(err) = self.faults.borrow_mut().restore_errs.remove(&id) {
            return Err(err);
        }
        self.inner.borrow_mut().restore(id)
    }
}

#[test]
fn engine_handles_displays_failure() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    backend.faults.borrow_mut().displays_err = Some(Error::Unsupported);
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    let err = engine.flush();
    assert_eq!(
        err,
        Err(EngineError::Backend {
            display: None,
            source: Error::Unsupported,
        })
    );
    assert_eq!(engine.confirmed(), None);
    assert!(backend.inner.borrow().applied.is_empty());
    Ok(())
}

#[test]
fn engine_skips_unmodified_display_on_first_failure() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    backend
        .faults
        .borrow_mut()
        .apply_errs
        .insert(1, Error::NoDisplay);
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    let err = engine.flush();
    assert_eq!(
        err,
        Err(EngineError::PartialApply {
            failed_display: 1,
            source: Error::NoDisplay,
            rollback_failures: vec![],
        })
    );
    assert!(engine.pending_restore_ids().is_empty());
    assert_eq!(engine.confirmed(), None);
    assert!(backend.inner.borrow().applied.is_empty());
    Ok(())
}

#[test]
fn engine_rolls_back_on_partial_failure() -> Result<(), String> {
    let orig = Ramp::identity(256);
    let backend = FaultGamma::with_ramps([(1, orig.clone()), (2, orig.clone())]);
    backend
        .faults
        .borrow_mut()
        .apply_errs
        .insert(2, Error::BadRamp);
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Night.tone())
        .map_err(|e| format!("{e:?}"))?;
    let err = engine.flush();
    assert_eq!(
        err,
        Err(EngineError::PartialApply {
            failed_display: 2,
            source: Error::BadRamp,
            rollback_failures: vec![],
        })
    );
    assert_eq!(backend.inner.borrow().restored, vec![1]);
    assert_eq!(backend.inner.borrow().ramp(1), Some(&orig));
    assert!(engine.pending_restore_ids().is_empty());
    assert_eq!(engine.confirmed(), None);
    Ok(())
}

#[test]
fn engine_retains_snapshot_after_rollback_failure() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    {
        let mut faults = backend.faults.borrow_mut();
        faults.apply_errs.insert(2, Error::BadRamp);
        faults.restore_errs.insert(1, Error::NoDisplay);
    }
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Night.tone())
        .map_err(|e| format!("{e:?}"))?;
    let err = engine.flush();
    assert_eq!(
        err,
        Err(EngineError::PartialApply {
            failed_display: 2,
            source: Error::BadRamp,
            rollback_failures: vec![(1, Error::NoDisplay)],
        })
    );
    assert_eq!(engine.pending_restore_ids(), vec![1]);

    engine.restore_all().map_err(|e| format!("{e:?}"))?;
    assert!(engine.pending_restore_ids().is_empty());
    assert_eq!(backend.inner.borrow().restored, vec![1]);
    Ok(())
}

#[test]
fn engine_retries_failed_restore() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    backend
        .faults
        .borrow_mut()
        .restore_errs
        .insert(1, Error::NoDisplay);

    let err = engine.restore_all();
    assert_eq!(
        err,
        Err(EngineError::RestoreFailed {
            failures: vec![(1, Error::NoDisplay)],
        })
    );
    assert_eq!(engine.pending_restore_ids(), vec![1]);
    assert_eq!(backend.inner.borrow().restored, vec![2]);

    engine.restore_all().map_err(|e| format!("{e:?}"))?;
    assert!(engine.pending_restore_ids().is_empty());
    assert_eq!(backend.inner.borrow().restored, vec![2, 1]);
    Ok(())
}

#[test]
fn engine_shutdown_cancels_and_restores() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    let mut engine =
        Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;

    engine
        .submit(Preset::Evening.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.flush().map_err(|e| format!("{e:?}"))?;
    let writes = backend.inner.borrow().applied.len();

    engine
        .submit(Preset::LateNight.tone())
        .map_err(|e| format!("{e:?}"))?;
    engine.shutdown().map_err(|e| format!("{e:?}"))?;

    assert!(engine.is_shut_down());
    assert_eq!(backend.inner.borrow().applied.len(), writes);
    assert_eq!(backend.inner.borrow().restored, vec![1, 2]);
    assert_eq!(engine.submit(Preset::Day.tone()), Err(EngineError::ShutDown));
    assert_eq!(engine.flush(), Err(EngineError::ShutDown));
    Ok(())
}

#[test]
fn engine_drop_is_idempotent_after_restore() -> Result<(), String> {
    let backend = FaultGamma::new(&[1, 2], 256);
    {
        let mut engine =
            Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;
        engine
            .submit(Preset::Evening.tone())
            .map_err(|e| format!("{e:?}"))?;
        engine.flush().map_err(|e| format!("{e:?}"))?;
        engine.shutdown().map_err(|e| format!("{e:?}"))?;
    }
    assert_eq!(backend.inner.borrow().restored, vec![1, 2]);
    Ok(())
}

#[test]
#[expect(
    clippy::panic,
    reason = "intentionally triggers unwinding to verify RAII Drop restoration"
)]
fn engine_drop_restores_on_scope_exit_and_unwind() -> Result<(), String> {
    let orig = Ramp::identity(256);
    let backend = FaultGamma::with_ramps([(1, orig.clone()), (2, orig.clone())]);
    {
        let mut engine =
            Engine::new(backend.clone(), FakeClock::at(0), 256).map_err(|e| format!("{e:?}"))?;
        engine
            .submit(Preset::Night.tone())
            .map_err(|e| format!("{e:?}"))?;
        engine.flush().map_err(|e| format!("{e:?}"))?;
    }
    assert_eq!(backend.inner.borrow().restored, vec![1, 2]);
    assert_eq!(backend.inner.borrow().ramp(1), Some(&orig));
    assert_eq!(backend.inner.borrow().ramp(2), Some(&orig));

    let backend_unwind = FaultGamma::with_ramps([(1, orig.clone())]);
    let res = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(mut engine) = Engine::new(backend_unwind.clone(), FakeClock::at(0), 256) {
            let _ = engine.submit(Preset::LateNight.tone());
            let _ = engine.flush();
            panic!("simulated unwind");
        }
    }));
    assert!(res.is_err());
    assert_eq!(backend_unwind.inner.borrow().restored, vec![1]);
    assert_eq!(backend_unwind.inner.borrow().ramp(1), Some(&orig));
    Ok(())
}
