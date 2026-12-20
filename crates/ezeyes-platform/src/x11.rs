//! Linux X11 gamma backend via pure-Rust `x11rb` `XRandR`.

use std::collections::BTreeMap;

use ezeyes_core::{Error, Gamma, Ramp};
use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

/// Categories of X11/XRandR failures mapped to [`ezeyes_core::Error`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum X11Failure {
    Connection,
    ExtensionMissing,
    CrtcNotFound,
    BadGammaSize,
}

/// `XRandR` CRTC gamma backend using pure-Rust `x11rb`.
pub struct X11Gamma {
    conn: RustConnection,
    root: u32,
    originals: BTreeMap<u32, Ramp>,
}

impl X11Gamma {
    /// Connects to the default X11 display and verifies `XRandR` >= 1.3.
    ///
    /// # Errors
    /// Returns [`Error::Unsupported`] if the connection or `XRandR` check fails.
    pub fn connect() -> Result<Self, Error> {
        let (conn, screen_num) =
            RustConnection::connect(None).map_err(|_| map_failure(X11Failure::Connection))?;
        let root = conn
            .setup()
            .roots
            .get(screen_num)
            .ok_or_else(|| map_failure(X11Failure::Connection))?
            .root;
        let version = conn
            .randr_query_version(1, 3)
            .map_err(|_| map_failure(X11Failure::ExtensionMissing))?
            .reply()
            .map_err(|_| map_failure(X11Failure::ExtensionMissing))?;
        if (version.major_version, version.minor_version) < (1, 3) {
            return Err(map_failure(X11Failure::ExtensionMissing));
        }
        Ok(Self {
            conn,
            root,
            originals: BTreeMap::new(),
        })
    }

    /// Reads the current gamma ramp for the given CRTC id.
    ///
    /// # Errors
    /// Returns [`Error::NoDisplay`] for unknown CRTCs, [`Error::BadRamp`] for invalid sizes,
    /// or [`Error::Unsupported`] on connection errors.
    pub fn read_ramp(&mut self, id: u32) -> Result<Ramp, Error> {
        let expected = self.gamma_size(id)?;
        let reply = self
            .conn
            .randr_get_crtc_gamma(id)
            .map_err(|_| map_failure(X11Failure::Connection))?
            .reply()
            .map_err(map_reply_error)?;
        ramp_from_channels(reply.red, reply.green, reply.blue, expected)
    }

    /// Returns the gamma table length for the given CRTC id.
    ///
    /// # Errors
    /// Returns [`Error::NoDisplay`] for unknown CRTCs, [`Error::BadRamp`] for invalid sizes,
    /// or [`Error::Unsupported`] on connection errors.
    pub fn gamma_size(&mut self, id: u32) -> Result<usize, Error> {
        let reply = self
            .conn
            .randr_get_crtc_gamma_size(id)
            .map_err(|_| map_failure(X11Failure::Connection))?
            .reply()
            .map_err(map_reply_error)?;
        if reply.size < 2 {
            return Err(map_failure(X11Failure::BadGammaSize));
        }
        Ok(usize::from(reply.size))
    }

    fn set_crtc_gamma(&self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        self.conn
            .randr_set_crtc_gamma(id, ramp.r(), ramp.g(), ramp.b())
            .map_err(|_| map_failure(X11Failure::Connection))?
            .check()
            .map_err(map_reply_error)?;
        self.conn
            .flush()
            .map_err(|_| map_failure(X11Failure::Connection))
    }

    fn fetch_crtc_record(&self, crtc: u32, timestamp: u32) -> Result<(u32, usize, u16), Error> {
        let info = self
            .conn
            .randr_get_crtc_info(crtc, timestamp)
            .map_err(|_| map_failure(X11Failure::Connection))?
            .reply();
        let output_count = match info {
            Ok(reply) => reply.outputs.len(),
            Err(ReplyError::X11Error(_)) => return Ok((crtc, 0, 0)),
            Err(ReplyError::ConnectionError(_)) => return Err(map_failure(X11Failure::Connection)),
        };
        let gamma = self
            .conn
            .randr_get_crtc_gamma_size(crtc)
            .map_err(|_| map_failure(X11Failure::Connection))?
            .reply();
        let gamma_size = match gamma {
            Ok(reply) => reply.size,
            Err(ReplyError::X11Error(_)) => 0,
            Err(ReplyError::ConnectionError(_)) => return Err(map_failure(X11Failure::Connection)),
        };
        Ok((crtc, output_count, gamma_size))
    }
}

impl Gamma for X11Gamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        let resources = self
            .conn
            .randr_get_screen_resources_current(self.root)
            .map_err(|_| map_failure(X11Failure::Connection))?
            .reply()
            .map_err(map_reply_error)?;
        let mut records = Vec::with_capacity(resources.crtcs.len());
        for crtc in resources.crtcs {
            records.push(self.fetch_crtc_record(crtc, resources.config_timestamp)?);
        }
        Ok(filter_active_crtcs(&records))
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        validate_ramp(ramp, ramp.len())?;
        let expected = self.gamma_size(id)?;
        validate_ramp(ramp, expected)?;
        if !self.originals.contains_key(&id) {
            let original = self.read_ramp(id)?;
            self.originals.insert(id, original);
        }
        self.set_crtc_gamma(id, ramp)
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        if let Some(original) = self.originals.get(&id).cloned() {
            return self.set_crtc_gamma(id, &original);
        }
        if self.displays()?.contains(&id) {
            return Ok(());
        }
        Err(map_failure(X11Failure::CrtcNotFound))
    }
}

impl Drop for X11Gamma {
    fn drop(&mut self) {
        for (&id, original) in &self.originals {
            let _ = self.set_crtc_gamma(id, original);
        }
    }
}

pub(crate) fn filter_active_crtcs(crtcs: &[(u32, usize, u16)]) -> Vec<u32> {
    let mut ids: Vec<u32> = crtcs
        .iter()
        .filter(|&&(_, outputs, gamma_size)| outputs > 0 && gamma_size >= 2)
        .map(|&(id, _, _)| id)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

pub(crate) fn validate_ramp(ramp: &Ramp, expected_len: usize) -> Result<(), Error> {
    if expected_len < 2
        || ramp.r().len() != expected_len
        || ramp.g().len() != expected_len
        || ramp.b().len() != expected_len
    {
        return Err(map_failure(X11Failure::BadGammaSize));
    }
    Ok(())
}

pub(crate) fn ramp_from_channels(
    r: Vec<u16>,
    g: Vec<u16>,
    b: Vec<u16>,
    expected_len: usize,
) -> Result<Ramp, Error> {
    if expected_len < 2
        || r.len() != expected_len
        || g.len() != expected_len
        || b.len() != expected_len
    {
        return Err(map_failure(X11Failure::BadGammaSize));
    }
    Ramp::new(r, g, b)
}

pub(crate) const fn map_failure(failure: X11Failure) -> Error {
    match failure {
        X11Failure::Connection | X11Failure::ExtensionMissing => Error::Unsupported,
        X11Failure::CrtcNotFound => Error::NoDisplay,
        X11Failure::BadGammaSize => Error::BadRamp,
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "passed directly to Result::map_err"
)]
fn map_reply_error(err: ReplyError) -> Error {
    match err {
        ReplyError::ConnectionError(_) => map_failure(X11Failure::Connection),
        ReplyError::X11Error(_) => map_failure(X11Failure::CrtcNotFound),
    }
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
