#[derive(Debug, Clone, PartialEq)]
pub enum CursorRes {
    CreateTip,
    CreateProject,
    ShowAll,
    ShowWhere,
    UpdateWhere,
    DeleteWhere,
}

#[derive(Debug, PartialEq, Clone)]
pub enum CommandErr {
    NotImplemented,
    InvalidSignature { expected: String, provided: String },
    InvalidCommand(String),
    InvalidFunction(String),
    InvalidFunctionFT(FunctionTypes),
}

#[derive(Debug, PartialEq, Clone)]
pub enum FunctionErr {
    NotImplemented,
    InvalidSignature {
        expected: String,
        provided: String,
    },
    InvalidArgument {
        expected: String,
        provided: String,
        reason: String,
    },
    PerformingError(String),
}

#[derive(Debug, PartialEq, Clone)]
pub enum ParsingErr {
    InvalidDatatype(String),
    InvalidColumn(String),
    MissingField(String),
    ExpectedDatatype { expected: String, provided: String },
}

#[derive(Debug, PartialEq, Clone)]
pub enum Error {
    GeneralErr(String),

    CmdErr(CommandErr),
    FuncErr(FunctionErr),

    DirNotFoundErr(String),
    DirCreateErr(String),

    OpenFileErr(String),
    CreateFileErr(String),
    WriteFileErr(String),
    RenameFileErr(String),

    ParseErr(ParsingErr),
    ValueErr { expected: String, provided: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FunctionTypes {
    All,
    Project,
    Tip,
    Where,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CommandTypes {
    Create,
    Delete,
    Update,
    Show,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TipCli {
    pub tip_dir: String,
    pub project_name: String,
    pub command: Command,
}

pub struct ParseFile;

impl ParseFile {
    pub const TOKEN_VARIABLE: char = '@';
    pub const TOKEN_ASSIGNMENT: char = ':';
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub ftype: FunctionTypes,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub ctype: CommandTypes,
    pub func: Function,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TipMeta {
    pub project: String,
    pub path: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum TipColTypes {
    Id(u32),
    Title(String),
    Critical(u8),
    Done(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TipFile {
    pub id: TipColTypes,
    pub title: TipColTypes,
    pub critical: TipColTypes,
    pub done: TipColTypes,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Con(Box<Condition>),
    Str(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    pub operator: String,
    pub lhs: Value,
    pub rhs: Value,
}

// No negative conditions possible, add `NOT`
impl Condition {
    pub const AND: &str = "and";
    pub const OR: &str = "or";
    pub const IS: &str = "is";
    pub const GT: &str = "gt";
    pub const LT: &str = "lt";
    pub const LE: &str = "le";
    pub const GE: &str = "ge";
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cursor {
    pub list: Option<Vec<TipFile>>,
    pub action: CursorRes,
}
