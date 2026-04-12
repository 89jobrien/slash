mod echo;
mod exec;
mod find;
mod obfsck;
mod read;
mod write;

pub use echo::Echo;
pub use exec::Exec;
pub use find::Find;
pub use obfsck::Obfsck;
pub use read::Read;
pub use write::Write;

use crate::command::SlashCommand;

/// Returns all built-in commands.
pub fn all() -> Vec<Box<dyn SlashCommand>> {
    vec![
        Box::new(Echo),
        Box::new(Read),
        Box::new(Write),
        Box::new(Exec),
        Box::new(Find),
        Box::new(Obfsck),
    ]
}
