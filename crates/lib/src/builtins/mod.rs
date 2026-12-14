//! Built-in command implementations and their default registry set.

mod echo;
#[cfg(feature = "exec")]
mod exec;
mod find;
#[cfg(feature = "obfsck")]
mod obfsck;
mod read;
mod write;

pub use echo::Echo;
#[cfg(feature = "exec")]
pub use exec::Exec;
pub use find::Find;
#[cfg(feature = "obfsck")]
pub use obfsck::Obfsck;
pub use read::Read;
pub use write::Write;

use crate::command::SlashCommand;

/// Returns all built-in commands.
pub fn all() -> Vec<Box<dyn SlashCommand>> {
    #[allow(unused_mut)]
    let mut cmds: Vec<Box<dyn SlashCommand>> = vec![
        Box::new(Echo),
        Box::new(Read),
        Box::new(Write),
        Box::new(Find),
    ];
    #[cfg(feature = "exec")]
    cmds.push(Box::new(Exec));
    #[cfg(feature = "obfsck")]
    cmds.push(Box::new(Obfsck));
    cmds
}
