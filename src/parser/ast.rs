#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub pipelines: Vec<Pipeline>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<Command>,
    pub operator: Option<Op>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    And,
    Or,
    Pipe,
    PipeErr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub raw: String,
    pub name: String,
    pub args: Vec<String>,
    pub priority: Priority,
    pub urgency: Urgency,
    pub test_id: Option<u32>,
    pub redirect: Option<Redirection>,
    pub pipe: Option<Op>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Max,
    High,
    Medium,
    Low,
    Lowest,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Urgency {
    None,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Redirection {
    Truncate(String),
    Append(String),
}

impl Command {
    pub fn new(name: String) -> Self {
        Self {
            raw: String::new(),
            name,
            args: vec![],
            priority: Priority::Low,
            urgency: Urgency::None,
            test_id: None,
            redirect: None,
            pipe: None,
        }
    }
}
