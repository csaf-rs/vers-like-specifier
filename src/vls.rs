//! The core [`Vls`] type.

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

use crate::Comparator;
use crate::constraint::{Constraint, ConstraintError, VersionString};
use crate::valid_chars::{VlsSpecialCharSet, collect_invalid_characters};
pub use crate::vls_error::VlsError;
use std::collections::{BTreeSet, HashSet};
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

/// A **VERS-like specifier** (vls).
///
/// vls is the `<constraints>` part of a [VERS](https://github.com/package-url/vers-spec)
/// URL *without* the `vers:<type>/` prefix.
///
/// It is an ordered, `|`-separated list of [`Constraint`] values.
///
/// Due to the unspecified format of the versions, only exact matching is possible and range containment checks are not supported.
///
/// Be aware that when parsing of a string into [`Vls`], the parser returns the first [`VlsError`] encountered in the parsing process.
/// This will obfuscate other errors that might appear further into the parsing process.
///
/// # Syntax
///
/// Derived from the [VERS specification](https://www.packageurl.org/docs/vers/how-to-parse),
/// its comments in
/// [CSAF 2.0](https://docs.oasis-open.org/csaf/csaf/v2.0/os/csaf-v2.0-os.html#31232-branches-type---name-under-product-version-range)
/// and
/// [CSAF 2.1](https://docs.oasis-open.org/csaf/csaf/v2.1/csaf-v2.1.html#branches-type---name-under-product-version-range).
///
/// There currently is no "official" grammar for VERS-like specifier / the `<constraints>` part of
/// VERS. This is a best-effort attempt used for this library.
///
/// Literal whitespace is not part of the grammar and is never trimmed, so it is rejected, including
/// around `|` and comparators. A space within a version must be percent-encoded as `%20`.
///
/// # Examples
///
/// ```
/// use vers_like_specifier::Vls;
///
/// let vls: Vls = "<=2".parse().unwrap();
/// assert_eq!(vls.constraints().len(), 1);
///
/// let vls: Vls = ">10.9a|!=10.9c|!=10.9f|<=10.9k".parse().unwrap();
/// assert_eq!(vls.constraints().len(), 4);
/// assert_eq!(vls.to_string(), ">10.9a|!=10.9c|!=10.9f|<=10.9k");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "UnvalidatedVls")]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Vls {
    /// An ordered, `|`-separated list of [`Constraint`] values (always non-empty).
    constraints: Vec<Constraint>,
}

#[derive(serde::Deserialize)]
struct UnvalidatedVls {
    constraints: Vec<Constraint>,
}

impl TryFrom<UnvalidatedVls> for Vls {
    type Error = VlsError;

    fn try_from(unvalidated: UnvalidatedVls) -> Result<Self, Self::Error> {
        Self::from_constraints(unvalidated.constraints)
    }
}

/// The result of a containment check performed by [`Vls::contains`].
///
/// Because the VERS type of a [`Vls`] is unspecified, containment can usually only be
/// resolved when the queried version exactly matches a constraint's version:
///
/// * [`Comparator::Equal`], [`Comparator::GreaterThanOrEqual`], [`Comparator::LessThanOrEqual`]:
///   an exact match means the version is contained (`x = x`, `x >= x`, `x <= x` all hold) →
///   [`Containment::Contained`].
/// * [`Comparator::NotEqual`], [`Comparator::LessThan`], [`Comparator::GreaterThan`]:
///   an exact match means the version is explicitly not contained (`x != x`, `x < x`, `x > x`
///   are always false) → [`Containment::NotContained`].
/// * No constraint's version matches exactly: containment cannot be resolved, as the VERS
///   type is unknown / unspecified → [`Containment::Undetermined`].
///
/// The one exception is a [`Vls`] that uses only exact-match comparators (i.e.
/// [`Comparator::Equal`] and/or [`Comparator::NotEqual`]).
/// Here, containment is reduced to a plain string comparison and is always decidable,
/// regardless of VERS type. In that case, *any* queried version resolves to either [`Containment::Contained`] or
/// [`Containment::NotContained`] depending on the exact-match comparator if there is a constraint with
/// the queried version, and always to [`Containment::NotContained`] if there is no constraint with that version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub enum Containment {
    /// The version is contained in the specifier.
    Contained,
    /// The version is explicitly not contained in the specifier.
    NotContained,
    /// Containment could not be determined: the version does not exactly match any
    /// constraint, and the (unspecified) VERS type does not allow any further
    /// comparison.
    Undetermined,
}

impl Vls {
    /// Return the constraints.
    pub fn constraints(&self) -> &[Constraint] {
        &self.constraints
    }

    /// Validate the invariants shared by parsing and deserialization.
    fn from_constraints(constraints: Vec<Constraint>) -> Result<Self, VlsError> {
        if constraints.is_empty() {
            return Err(VlsError::EmptyInput);
        }

        // Check for duplicate constraints
        let mut seen_versions: HashSet<&VersionString> = HashSet::new();
        let mut duplicate_versions: Option<BTreeSet<String>> = None;
        for c in &constraints {
            if !seen_versions.insert(c.version()) {
                duplicate_versions
                    .get_or_insert_default()
                    .insert(c.version().to_string());
            }
        }
        if let Some(duplicate_versions) = duplicate_versions {
            return Err(VlsError::DuplicateConstraintVersions(duplicate_versions));
        }

        if constraints.len() == 1 && matches!(constraints[0].comparator(), Comparator::Equal) {
            return Err(VlsError::SingleVersionNotAllowed(
                constraints[0].version().to_string(),
            ));
        }

        Ok(Self { constraints })
    }

    /// Return the [`Containment`] of the given `version` in this specifier.
    ///
    /// Because the VERS type of a [`Vls`] is unspecified, order-based containment
    /// checks (e.g. whether some version falls between two others) are not possible. Only
    /// constraints using an exact-match comparator can resolve this check:
    ///
    /// * [`Comparator::Equal`], [`Comparator::GreaterThanOrEqual`], [`Comparator::LessThanOrEqual`]:
    ///   if their version is exactly equal to `version`, it is contained (`x = x`, `x >= x`, `x <= x`
    ///   all hold) → [`Containment::Contained`].
    /// * [`Comparator::NotEqual`]: if its version is exactly equal to `version`, it is explicitly
    ///   excluded, so it is not contained → [`Containment::NotContained`].
    /// * [`Comparator::LessThan`], [`Comparator::GreaterThan`]: an exact match can never be
    ///   contained, since `x < x` and `x > x` are always false → [`Containment::NotContained`].
    ///
    /// If `version` does not exactly match any constraint's version, containment cannot be
    /// determined (the VERS type is unspecified), so this returns [`Containment::Undetermined`].
    ///
    /// The one exception is a [`Vls`] that uses only exact-match comparators (i.e.
    /// [`Comparator::Equal`] and/or [`Comparator::NotEqual`]).
    /// Here, containment is reduced to a plain string comparison and is always decidable,
    /// regardless of VERS type. In that case, *any* queried version resolves to either [`Containment::Contained`] or
    ///  [`Containment::NotContained`] depending on the exact-match comparator if there is a constraint with
    /// the queried version, and always to [`Containment::NotContained`] if there is no constraint with that version.
    ///
    /// Note that a [`Vls`] cannot contain two constraints with the same version string (regardless
    /// of comparator), so at most one constraint can ever match `version` exactly.
    ///
    /// Surrounding whitespace in `version` is stripped before comparing, since a `Vls` never contains
    /// whitespace. Whitespace within `version` is not stripped.
    ///
    /// # Examples
    ///
    /// ```
    /// use vers_like_specifier::{Containment, Vls};
    ///
    /// let vls: Vls = ">=1.0.0|!=1.5.0|<=2.0.0".parse().unwrap();
    /// assert_eq!(vls.contains("1.0.0"), Containment::Contained);
    /// assert_eq!(vls.contains("2.0.0"), Containment::Contained);
    /// assert_eq!(vls.contains("1.5.0"), Containment::NotContained);
    /// assert_eq!(vls.contains("1.6.0"), Containment::Undetermined);
    /// assert_eq!(vls.contains("  1.0.0  "), Containment::Contained);
    ///
    /// ```
    pub fn contains(&self, version: &str) -> Containment {
        let version = version.trim();

        let is_enumerated = self
            .constraints
            .iter()
            .all(|c| matches!(c.comparator(), Comparator::Equal | Comparator::NotEqual));

        if is_enumerated {
            // there are only exact-match constraints, so we can determine containment based on whether the version is in the set of exact-match constraints
            // if it's not, it is not contained
            self.constraints
                .iter()
                .find(|c| c.version().as_str() == version)
                .map_or(Containment::NotContained, |c| match c.comparator() {
                    Comparator::Equal => Containment::Contained,
                    Comparator::NotEqual => Containment::NotContained,
                    _ => {
                        unreachable!("is_enumerated guarantees only Equal or NotEqual comparators")
                    }
                })
        } else {
            // there is a range somewhere - we can only go off of exact matches
            self.constraints
                .iter()
                .find(|c| c.version().as_str() == version)
                .map_or(Containment::Undetermined, |c| match c.comparator() {
                    Comparator::Equal
                    | Comparator::GreaterThanOrEqual
                    | Comparator::LessThanOrEqual => Containment::Contained,
                    Comparator::NotEqual | Comparator::LessThan | Comparator::GreaterThan => {
                        Containment::NotContained
                    }
                })
        }
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl Vls {
    /// Parse a `vls` as a [`Vls`] string, exposed as the static `Vls.parse(vls)` in JS.
    ///
    /// # Errors
    /// Throws a JS `Error` if `vls` is not a valid VERS-like specifier.
    #[wasm_bindgen(js_name = parse)]
    pub fn wasm_parse(vls: &str) -> Result<Vls, VlsError> {
        vls.parse()
    }

    /// Return the [`Containment`] of the given `version` in this specifier, exposed as the
    /// instance method `vls.contains(version)` in JS.
    #[wasm_bindgen(js_name = contains)]
    pub fn wasm_contains(&self, version: &str) -> Containment {
        self.contains(version)
    }

    /// Return the constraints, exposed as the `vls.constraints` getter in JS.
    #[wasm_bindgen(getter, js_name = constraints)]
    pub fn wasm_constraints(&self) -> Vec<Constraint> {
        self.constraints.clone()
    }

    /// Return the canonical vls string, exposed as `vls.toString()` in JS.
    #[wasm_bindgen(js_name = toString)]
    pub fn wasm_to_string(&self) -> String {
        self.to_string()
    }
}

impl FromStr for Vls {
    type Err = VlsError;

    /// Try to parse the provided string as [Vls].
    ///
    /// The first failing check determines the error:
    /// 1. Blank input → [`VlsError::EmptyInput`]; a lone `*` → [`VlsError::ForbiddenAnyUsed`].
    /// 2. A character outside the constraints grammar → [`VlsError::InvalidCharacters`]. Whitespace passes this check.
    /// 3. Each `|`-separated segment is parsed as a [`Constraint`]. Empty segments or versions and invalid
    ///    version characters, including any literal whitespace, → [`VlsError::InvalidConstraints`].
    /// 4. Duplicate versions, regardless of comparator → [`VlsError::DuplicateConstraintVersions`].
    /// 5. A single constraint with the implicit `=` comparator → [`VlsError::SingleVersionNotAllowed`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Blank and wildcard checks ignore surrounding whitespace; all other checks see the raw input.
        let trimmed = s.trim();

        // If the string is empty, return an error
        if trimmed.is_empty() {
            return Err(VlsError::EmptyInput);
        }

        // If the string is a single wildcard, return an error
        if trimmed == "*" {
            return Err(VlsError::ForbiddenAnyUsed);
        }

        // Reject any character that is not part of the 'constraints' grammar.
        if let Some(invalid) = collect_invalid_characters(s, VlsSpecialCharSet::ConstraintsString) {
            return Err(VlsError::InvalidCharacters(invalid));
        }

        let parts: Vec<&str> = s.split('|').collect();

        // Parse the constraints, generating parsed Constraint or ConstraintErrors for each
        let mut constraints: Vec<Constraint> = Vec::with_capacity(parts.len());
        let mut constraint_errors: Option<Vec<ConstraintError>> = None;

        for part in parts {
            match part.parse::<Constraint>() {
                Ok(constraint) => constraints.push(constraint),
                Err(error) => constraint_errors.get_or_insert_default().push(error),
            }
        }

        // Report constraint errors before parse errors
        if let Some(constraint_errors) = constraint_errors {
            return Err(VlsError::InvalidConstraints(constraint_errors));
        }

        Self::from_constraints(constraints)
    }
}

impl Display for Vls {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let mut iter = self.constraints.iter();
        if let Some(first) = iter.next() {
            first.fmt(f)?;
            for c in iter {
                f.write_str("|")?;
                c.fmt(f)?;
            }
        }
        Ok(())
    }
}
