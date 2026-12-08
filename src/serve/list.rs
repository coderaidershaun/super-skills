//! Provides the `list` command, one line for each served skill with its name, layer and short description, to support
//! a person who browses the library from a shell so that they can pick a skill to `add` by name.

use std::io::{self, Write};
use std::process::ExitCode;

use super::served::Served;
use super::{ServeOptions, fail};
use crate::search::Layer;

const LISTED: u8 = 0;
const REFUSED: u8 = 1;
const WRONG_USE: u8 = 2;

/// Prints each served skill in name order: its name, padded to the longest name, its layer, then
/// its card. A skill of a layer that `layers` does not name is left out, unless `layers` is empty.
pub(crate) fn run(layers: &[String], options: &ServeOptions) -> ExitCode {
    let served = match Served::open(options) {
        Ok(served) => served,
        Err(error) => return fail(&error.to_string(), WRONG_USE),
    };
    let scan = match served.scan() {
        Ok(scan) => scan,
        Err(error) => return fail(&error.message, REFUSED),
    };
    let mut skills: Vec<(&str, &str, &str)> = scan
        .served()
        .map(|entry| {
            let layer = scan.layers.layer(&entry.name).name();
            (entry.name.as_str(), layer, entry.card.as_str())
        })
        .filter(|(_, layer, _)| layers.is_empty() || layers.iter().any(|wanted| wanted == layer))
        .collect();
    skills.sort_unstable();
    let width = skills
        .iter()
        .map(|(name, _, _)| name.len())
        .max()
        .unwrap_or(0);
    let layer_width = Layer::ALL.map(|layer| layer.name().len()).into_iter().max();
    let layer_width = layer_width.unwrap_or(0);
    let mut stdout = io::stdout().lock();
    for (name, layer, card) in skills {
        match writeln!(stdout, "{name:width$}  {layer:layer_width$}  {card}") {
            Ok(()) => {}
            // A reader such as `head` that stops early is not a failure of the list.
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => break,
            Err(error) => {
                return fail(
                    &format!("cannot write the list on stdout: {error}"),
                    REFUSED,
                );
            }
        }
    }
    ExitCode::from(LISTED)
}
