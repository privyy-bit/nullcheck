//! Running published verifier vectors before a report may name them.
//!
//! Nullcheck ships no upstream verifier or vectors. This module is the gate an
//! adapter author uses: [`Conformance`] cannot be constructed any other way.

use std::fmt;

/// One verifier test vector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vector {
    /// Serialized proof.
    pub proof: Vec<u8>,
    /// Serialized public inputs.
    pub public_inputs: Vec<u8>,
    /// Whether the publisher says the verifier must accept it.
    pub valid: bool,
}

/// Record that a verifier agreed with every vector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conformance {
    source: String,
    accepted: usize,
    rejected: usize,
}

/// Why a conformance run did not produce a [`Conformance`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConformanceError {
    /// The set lacks a valid or an invalid vector, so it cannot tell a verifier
    /// from a constant answer.
    Incomplete,
    /// The verifier disagreed with the vector at this index.
    Disagreed {
        /// Position in the input slice.
        index: usize,
    },
}

impl fmt::Display for ConformanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConformanceError::Incomplete => {
                f.write_str("vectors need at least one valid and one invalid case")
            }
            ConformanceError::Disagreed { index } => {
                write!(f, "verifier disagreed with vector {index}")
            }
        }
    }
}

impl std::error::Error for ConformanceError {}

impl Conformance {
    /// Run `verify` over every vector. `source` should name the publisher and
    /// pinned revision, because it is printed in reports.
    pub fn run(
        source: &str,
        vectors: &[Vector],
        verify: impl Fn(&[u8], &[u8]) -> bool,
    ) -> Result<Conformance, ConformanceError> {
        let accepted = vectors.iter().filter(|v| v.valid).count();
        let rejected = vectors.len() - accepted;
        if accepted == 0 || rejected == 0 {
            return Err(ConformanceError::Incomplete);
        }
        if let Some(index) = vectors
            .iter()
            .position(|v| verify(&v.proof, &v.public_inputs) != v.valid)
        {
            return Err(ConformanceError::Disagreed { index });
        }
        Ok(Conformance {
            source: source.to_string(),
            accepted,
            rejected,
        })
    }

    /// Publisher and revision of the vectors.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Number of vectors the verifier correctly accepted.
    pub fn accepted(&self) -> usize {
        self.accepted
    }

    /// Number of vectors the verifier correctly rejected.
    pub fn rejected(&self) -> usize {
        self.rejected
    }
}
