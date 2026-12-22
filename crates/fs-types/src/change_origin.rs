//! `ChangeOrigin`: who and where a change came from (person, program, instance, device), the ONE copy (move 8, row 16).
//!
//! Pattern: Value Object (private fields, parsed once at the edge: §7a.7). Two crates kept their own copy (the module `Origin` of
//! fs-interfaces with the person, and the `Origin` of fs-objects without it, the person living in its `By`); this replaces both. The
//! provenance [`Origin`](crate::Origin) is another thing (how a FACT reached us) and keeps its name. An origin that tells nothing is
//! [`ChangeOrigin::untold`]: it names nobody and takes nothing, so no caller can put a person into it.

use crate::value::one_line;
use crate::{Reference, TypeProblem};

/// Longest program id, instance or device key, in characters.
const PART_MAX: usize = 255;

/// Where a change came from: the person of the connection, the program (an `AppStream` id), its instance and the device. Every
/// part may be missing (a single place, a mesh, no server needed), but a part that is there is one checked line.
///
/// There is no `Default`: losing the origin must be said with [`ChangeOrigin::untold`], never by a silent `default()`.
///
/// ```compile_fail,E0599
/// let nobody = fs_kernel_types::ChangeOrigin::default();
/// ```
///
/// The fields are private: an origin is made by [`ChangeOrigin::new`] (parsed once) and then only read.
///
/// ```compile_fail,E0616
/// fn forge(origin: &mut fs_kernel_types::ChangeOrigin) {
///     origin.person = None;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChangeOrigin {
    person: Option<Reference>,
    program: Option<String>,
    instance: Option<String>,
    device: Option<String>,
}

/// An empty text is "not said"; any other text is one checked line.
fn part(text: &str) -> Result<Option<String>, TypeProblem> {
    if text.trim().is_empty() {
        Ok(None)
    } else {
        one_line(text, PART_MAX).map(Some)
    }
}

impl ChangeOrigin {
    /// An origin of `person` with program, instance and device (an empty text means "not said").
    ///
    /// # Errors
    /// `Character` or `TooLong` for a part that is there but is not one clean line.
    pub fn new(
        person: Option<Reference>,
        program: &str,
        instance: &str,
        device: &str,
    ) -> Result<Self, TypeProblem> {
        Ok(Self {
            person,
            program: part(program)?,
            instance: part(instance)?,
            device: part(device)?,
        })
    }

    /// The origin that tells nothing (for an exit that must not say where a change came from).
    #[must_use]
    pub fn untold() -> Self {
        Self {
            person: None,
            program: None,
            instance: None,
            device: None,
        }
    }

    /// The person of the connection, when it is said.
    #[must_use]
    pub fn person(&self) -> Option<&Reference> {
        self.person.as_ref()
    }

    /// The `AppStream` id of the program, when it is said.
    #[must_use]
    pub fn program(&self) -> Option<&str> {
        self.program.as_deref()
    }

    /// The instance of the program, when it is said.
    #[must_use]
    pub fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }

    /// The device key, when it is said.
    #[must_use]
    pub fn device(&self) -> Option<&str> {
        self.device.as_deref()
    }

    /// Whether the origin tells nothing at all.
    #[must_use]
    pub fn is_untold(&self) -> bool {
        *self == Self::untold()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_part_is_not_said_and_a_clean_part_is_kept() {
        let o = ChangeOrigin::new(None, "net.freesynergy.Tasks", "", " laptop ").unwrap();
        assert_eq!(o.program(), Some("net.freesynergy.Tasks"));
        assert_eq!(o.instance(), None);
        assert_eq!(o.device(), Some("laptop"), "trimmed");
        assert!(!o.is_untold());
    }

    #[test]
    fn a_part_with_a_control_character_or_too_long_is_refused_at_the_edge() {
        assert_eq!(
            ChangeOrigin::new(None, "a\nb", "", "").unwrap_err(),
            TypeProblem::Character
        );
        assert_eq!(
            ChangeOrigin::new(None, "", &"x".repeat(PART_MAX + 1), "").unwrap_err(),
            TypeProblem::TooLong
        );
    }

    #[test]
    fn the_untold_origin_names_nothing() {
        let o = ChangeOrigin::untold();
        assert!(o.is_untold());
        assert_eq!(
            (o.person(), o.program(), o.instance(), o.device()),
            (None, None, None, None)
        );
        assert_eq!(o, ChangeOrigin::new(None, "", "  ", "").unwrap());
    }
}
