//! Captures native startup input once without changing the process working directory.

mod c_application_arguments;
pub(crate) use c_application_arguments::ApplicationArguments;
#[cfg(test)]
mod tests;
