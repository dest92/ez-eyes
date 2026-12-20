//! Linux X11 gamma backend via pure-Rust `x11rb` XRandR.

use std::collections::BTreeMap;

use ezeyes_core::{Error, Gamma, Ramp};
use x11rb::rust_connection::RustConnection;

/// Categories of X11/XRandR failures mapped to [`ezeyes_core::Error`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum X11Failure {
    Connection,
    ExtensionMissing,
    CrtcNotFound,
    BadGammaSize,
}

/// XRandR CRTC gamma backend using pure-Rust `x11rb`.
pub struct X11Gamma {
    #[expect(dead_code, reason = "TDD stub before implementation")]
    conn: RustConnection,
    #[expect(dead_code, reason = "TDD stub before implementation")]
    root: u32,
    #[expect(dead_code, reason = "TDD stub before implementation")]
    originals: BTreeMap<u32, Ramp>,
}

impl X11Gamma {
    /// Connects to the default X11 display and verifies XRandR >= 1.3.
    ///
    /// # Errors
    /// Returns [`Error::Unsupported`] if the connection or XRandR check fails.
    pub fn connect() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    /// Reads the current gamma ramp for the given CRTC id.
    ///
    /// # Errors
    /// Returns [`Error::NoDisplay`] for unknown CRTCs, [`Error::BadRamp`] for invalid sizes,
    /// or [`Error::Unsupported`] on connection errors.
    pub fn read_ramp(&mut self, _id: u32) -> Result<Ramp, Error> {
        Err(Error::Unsupported)
    }

    /// Returns the gamma table length for the given CRTC id.
    ///
    /// # Errors
    /// Returns [`Error::NoDisplay`] for unknown CRTCs, [`Error::BadRamp`] for invalid sizes,
    /// or [`Error::Unsupported`] on connection errors.
    pub fn gamma_size(&mut self, _id: u32) -> Result<usize, Error> {
        Err(Error::Unsupported)
    }
}

impl Gamma for X11Gamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        Err(Error::Unsupported)
    }

    fn apply(&mut self, _id: u32, _ramp: &Ramp) -> Result<(), Error> {
        Err(Error::Unsupported)
    }

    fn restore(&mut self, _id: u32) -> Result<(), Error> {
        Err(Error::Unsupported)
    }
}

pub(crate) fn filter_active_crtcs(_crtcs: &[(u32, usize, u16)]) -> Vec<u32> {
    Vec::new()
}

pub(crate) fn validate_ramp(_ramp: &Ramp, _expected_len: usize) -> Result<(), Error> {
    Err(Error::Unsupported)
}

pub(crate) fn ramp_from_channels(
    _r: Vec<u16>,
    _g: Vec<u16>,
    _b: Vec<u16>,
    _expected_len: usize,
) -> Result<Ramp, Error> {
    Err(Error::Unsupported)
}

pub(crate) const fn map_failure(_failure: X11Failure) -> Error {
    Error::Unsupported
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_filter_active_crtcs() {
        let records = [
            (44, 1, 256),
            (12, 0, 256),
            (18, 2, 1024),
            (44, 1, 256),
            (9, 1, 1),
            (7, 1, 0),
        ];
        assert_eq!(filter_active_crtcs(&records), vec![18, 44]);
    }

    #[test]
    fn x11_validate_ramp_checks_shape_and_length() {
        let ok = Ramp::identity(4);
        assert_eq!(validate_ramp(&ok, 4), Ok(()));
        assert_eq!(validate_ramp(&ok, 2), Err(Error::BadRamp));
        assert_eq!(validate_ramp(&ok, 1), Err(Error::BadRamp));
        assert_eq!(validate_ramp(&ok, 0), Err(Error::BadRamp));

        let ragged = Ramp::from_raw_for_test(vec![0, 1, 2, 3], vec![0, 1, 2, 3], vec![0, 1, 2]);
        assert_eq!(validate_ramp(&ragged, 4), Err(Error::BadRamp));
    }

    #[test]
    fn x11_ramp_from_channels_validates_reply() -> Result<(), Error> {
        let ramp = ramp_from_channels(vec![0, 65535], vec![0, 32768], vec![0, 16384], 2)?;
        assert_eq!(ramp.r(), &[0, 65535]);
        assert_eq!(ramp.g(), &[0, 32768]);
        assert_eq!(ramp.b(), &[0, 16384]);

        assert_eq!(
            ramp_from_channels(vec![0, 1], vec![0], vec![0, 1], 2),
            Err(Error::BadRamp)
        );
        assert_eq!(
            ramp_from_channels(vec![0], vec![0], vec![0], 1),
            Err(Error::BadRamp)
        );
        assert_eq!(
            ramp_from_channels(vec![0, 1], vec![0, 1], vec![0, 1], 4),
            Err(Error::BadRamp)
        );
        Ok(())
    }

    #[test]
    fn x11_error_mapping() {
        assert_eq!(map_failure(X11Failure::Connection), Error::Unsupported);
        assert_eq!(
            map_failure(X11Failure::ExtensionMissing),
            Error::Unsupported
        );
        assert_eq!(map_failure(X11Failure::CrtcNotFound), Error::NoDisplay);
        assert_eq!(map_failure(X11Failure::BadGammaSize), Error::BadRamp);
    }
}
