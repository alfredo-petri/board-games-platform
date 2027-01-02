use crate::limits;

/// What prevents a document from being valid, and in which field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// JSON Pointer. Empty for the whole document.
    pub path: String,
    pub code: Code,
    /// The broken limit or, for `UnsupportedVersion`, the supported format.
    pub limit: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    DocumentTooLarge,
    DocumentTooDeep,
    InvalidJson,
    UnsupportedVersion,
    MissingField,
    UnknownField,
    ExpectedObject,
    ExpectedList,
    ExpectedText,
    ExpectedInteger,
    ExpectedBoolean,
    ExpectedValue,
    ExpectedCondition,
    ExpectedNext,
    InvalidId,
    InvalidText,
    UnknownOption,
    UnauthorizedResource,
    UnknownOperation,
    MisplacedOperation,
    UnavailableOperation,
    BelowMinimum,
    AboveMaximum,
    TooFewItems,
    TooManyItems,
    DuplicateItem,
    UnknownReference,
    UnboundedCycle,
    ComputedCycle,
    TooManyPieces,
    TooManyRepeats,
    TooManyOperations,
}

impl Code {
    /// The codes of `contracts/game-spec/cases.json`, in the same order.
    pub const ALL: [Self; 32] = [
        Self::DocumentTooLarge,
        Self::DocumentTooDeep,
        Self::InvalidJson,
        Self::UnsupportedVersion,
        Self::MissingField,
        Self::UnknownField,
        Self::ExpectedObject,
        Self::ExpectedList,
        Self::ExpectedText,
        Self::ExpectedInteger,
        Self::ExpectedBoolean,
        Self::ExpectedValue,
        Self::ExpectedCondition,
        Self::ExpectedNext,
        Self::InvalidId,
        Self::InvalidText,
        Self::UnknownOption,
        Self::UnauthorizedResource,
        Self::UnknownOperation,
        Self::MisplacedOperation,
        Self::UnavailableOperation,
        Self::BelowMinimum,
        Self::AboveMaximum,
        Self::TooFewItems,
        Self::TooManyItems,
        Self::DuplicateItem,
        Self::UnknownReference,
        Self::UnboundedCycle,
        Self::ComputedCycle,
        Self::TooManyPieces,
        Self::TooManyRepeats,
        Self::TooManyOperations,
    ];

    /// The text of the code in the contract.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DocumentTooLarge => "document_too_large",
            Self::DocumentTooDeep => "document_too_deep",
            Self::InvalidJson => "invalid_json",
            Self::UnsupportedVersion => "unsupported_version",
            Self::MissingField => "missing_field",
            Self::UnknownField => "unknown_field",
            Self::ExpectedObject => "expected_object",
            Self::ExpectedList => "expected_list",
            Self::ExpectedText => "expected_text",
            Self::ExpectedInteger => "expected_integer",
            Self::ExpectedBoolean => "expected_boolean",
            Self::ExpectedValue => "expected_value",
            Self::ExpectedCondition => "expected_condition",
            Self::ExpectedNext => "expected_next",
            Self::InvalidId => "invalid_id",
            Self::InvalidText => "invalid_text",
            Self::UnknownOption => "unknown_option",
            Self::UnauthorizedResource => "unauthorized_resource",
            Self::UnknownOperation => "unknown_operation",
            Self::MisplacedOperation => "misplaced_operation",
            Self::UnavailableOperation => "unavailable_operation",
            Self::BelowMinimum => "below_minimum",
            Self::AboveMaximum => "above_maximum",
            Self::TooFewItems => "too_few_items",
            Self::TooManyItems => "too_many_items",
            Self::DuplicateItem => "duplicate_item",
            Self::UnknownReference => "unknown_reference",
            Self::UnboundedCycle => "unbounded_cycle",
            Self::ComputedCycle => "computed_cycle",
            Self::TooManyPieces => "too_many_pieces",
            Self::TooManyRepeats => "too_many_repeats",
            Self::TooManyOperations => "too_many_operations",
        }
    }
}

impl Problem {
    pub(crate) fn new(path: impl Into<String>, code: Code) -> Self {
        Self {
            path: path.into(),
            code,
            limit: None,
        }
    }

    pub(crate) fn with_limit(path: impl Into<String>, code: Code, limit: i64) -> Self {
        Self {
            path: path.into(),
            code,
            limit: Some(limit),
        }
    }

    /// With a limit that counts something.
    pub(crate) fn with_count(path: impl Into<String>, code: Code, limit: usize) -> Self {
        Self::with_limit(path, code, i64::try_from(limit).unwrap_or(i64::MAX))
    }
}

/// The pointer to a field inside the path.
pub(crate) fn pointer(path: &str, key: &str) -> String {
    let key = key.replace('~', "~0").replace('/', "~1");
    format!("{path}/{key}")
}

/// The first problems in the order of the contract, by path and then by code.
pub(crate) fn in_order(mut problems: Vec<Problem>) -> Vec<Problem> {
    // The bytes of UTF-8 have the same order as the code points.
    problems.sort_by(|a, b| {
        let by_path = a.path.cmp(&b.path);
        by_path.then_with(|| a.code.as_str().cmp(b.code.as_str()))
    });
    problems.truncate(limits::PROBLEMS);
    problems
}
