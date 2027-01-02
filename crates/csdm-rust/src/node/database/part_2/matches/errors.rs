use super::super::types::DatabasePart2Error;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/checksums-mismatch.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChecksumsMismatch;

impl ChecksumsMismatch {
    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::ChecksumsMismatch
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/duplicated-match-checksum.ts
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicatedMatchChecksum {
    pub cause: String,
}

impl DuplicatedMatchChecksum {
    pub fn new(cause: impl Into<String>) -> Self {
        Self {
            cause: cause.into(),
        }
    }

    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::DuplicatedMatchChecksum { cause: self.cause }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/insert-rounds-error.ts
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertRoundsError {
    pub cause: String,
}

impl InsertRoundsError {
    pub fn new(cause: impl Into<String>) -> Self {
        Self {
            cause: cause.into(),
        }
    }

    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::InsertRoundsError { cause: self.cause }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/invalid-match-date.ts
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMatchDate {
    pub value: String,
}

impl InvalidMatchDate {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::InvalidMatchDate { value: self.value }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/match-not-found.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchNotFound;

impl MatchNotFound {
    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::MatchNotFound
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::types::ErrorCode;
    use super::*;

    #[test]
    fn match_errors_map_to_expected_error_codes() {
        assert_eq!(ChecksumsMismatch.into_error().error_code(), Some(ErrorCode::ChecksumsMismatch));
        assert_eq!(
            DuplicatedMatchChecksum::new("matches_pkey").into_error().error_code(),
            Some(ErrorCode::InsertMatchDuplicatedChecksum)
        );
        assert_eq!(
            InsertRoundsError::new("bad csv").into_error().error_code(),
            Some(ErrorCode::InsertRoundsError)
        );
        assert_eq!(
            InvalidMatchDate::new("not-a-date").into_error().error_code(),
            Some(ErrorCode::InvalidMatchDate)
        );
        assert_eq!(MatchNotFound.into_error().error_code(), Some(ErrorCode::MatchNotFound));
    }
}
