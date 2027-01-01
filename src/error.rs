use crate::{CommandErr, Error, FunctionErr, ParsingErr};

impl std::fmt::Display for FunctionErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotImplemented => f.write_str("Function Not Implemented"),
            Self::InvalidSignature { expected, provided } => write!(
                f,
                "Invalid Function Signature: Expected: {expected} | Provided: {provided}"
            ),
            Self::InvalidArgument {
                expected,
                provided,
                reason,
            } => write!(
                f,
                "Invalid Arguments: {reason} Expected: {expected} | Provided: {provided}"
            ),
            Self::PerformingError(err) => write!(f, "Performing error: {err}"),
        }
    }
}

impl std::fmt::Display for CommandErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotImplemented => f.write_str("Command Not Implemented."),
            Self::InvalidSignature { expected, provided } => write!(
                f,
                "Invalid Command: Expected: {expected} | Provided {provided}"
            ),
            Self::InvalidCommand(cmd) => write!(f, "Invalid Command: {cmd}"),
            Self::InvalidFunction(fun) => {
                write!(f, "Invalid Function for this Command: {fun}")
            }
            Self::InvalidFunctionFT(ft) => {
                write!(f, "Invalid Function type: {ft}")
            }
        }
    }
}

impl std::fmt::Display for ParsingErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDatatype(dt) => write!(f, "Invalid datatype: {dt}"),
            Self::InvalidColumn(c) => write!(f, "Invalid column: {c}"),
            Self::MissingField(fd) => write!(f, "Missing Field: {fd}"),
            Self::ExpectedDatatype { expected, provided } => write!(
                f,
                "Invalid datatype: Expected: {expected} | Provided: {provided}"
            ),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GeneralErr(err) => f.write_str(format!("Error: {err}").as_str()),
            Self::CmdErr(err) => write!(f, "{err}"),
            Self::FuncErr(err) => write!(f, "{err}"),
            Self::DirNotFoundErr(err) => write!(f, "Directory not found: {err}"),
            Self::DirCreateErr(err) => write!(f, "Couldn't create new directory: {err}"),
            Self::CreateFileErr(err) => write!(f, "Couldn't create new file: {err}"),
            Self::WriteFileErr(err) => write!(f, "Couldn't write to file: {err}"),
            Self::RenameFileErr(err) => write!(f, "Couldn't rename file: {err}"),
            Self::OpenFileErr(err) => write!(f, "Couldn't open file: {err}"),
            Self::ParseErr(err) => write!(f, "Parsing Error: {err}"),
            Self::ValueErr { expected, provided } => {
                write!(
                    f,
                    "Value error: Expected: {expected} | Provided: {provided}"
                )
            }
        }
    }
}

impl From<FunctionErr> for Error {
    fn from(err: FunctionErr) -> Self {
        Error::FuncErr(err)
    }
}
impl From<CommandErr> for Error {
    fn from(err: CommandErr) -> Self {
        Error::CmdErr(err)
    }
}
impl From<ParsingErr> for Error {
    fn from(err: ParsingErr) -> Self {
        Error::ParseErr(err)
    }
}
