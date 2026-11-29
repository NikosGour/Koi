use tracing_subscriber::fmt::{FormatFields, format};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
pub struct ColoredFieldFormatter {}

impl ColoredFieldFormatter {
    pub fn formatter() -> impl for<'writer> FormatFields<'writer> {
        format::debug_fn(|writer, field, value| {
            if field.name() == "message" {
                write!(writer, "{value:?}")
            } else if field.name().contains("error") {
                write!(
                    writer,
                    " | {BOLD}{}{RESET}: {RED}{value:?}{RESET}",
                    field.name()
                )
            } else {
                write!(
                    writer,
                    " | {BOLD}{}{RESET}: {GREEN}{value:?}{RESET}",
                    field.name()
                )
            }
        })
    }
}
