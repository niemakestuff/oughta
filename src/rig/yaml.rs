//! `yaml.decode`: YAML text as the values `json.decode` gives for the same data, read with the
//! parser and rules of the spec.

use starlark::environment::GlobalsBuilder;
use starlark::starlark_module;
use starlark::values::{Heap, Value};

use crate::rig::rig_error;

/// Adds the namespace `yaml` to the globals.
pub fn register(globals: &mut GlobalsBuilder) {
    globals.namespace("yaml", yaml_members);
}

#[starlark_module]
fn yaml_members(builder: &mut GlobalsBuilder) {
    /// The value of one YAML document: dicts, lists, strings, ints, floats, bools and None.
    fn decode<'v>(
        #[starlark(require = pos)] text: &str,
        heap: Heap<'v>,
    ) -> starlark::Result<Value<'v>> {
        match crate::fsutil::yaml_as_json(text) {
            Ok(value) => Ok(heap.alloc(value)),
            Err(e) => {
                let at = match e.line() {
                    0 => String::new(),
                    line => format!("line {line}: "),
                };
                Err(rig_error(&format!(
                    "yaml.decode: {at}{}",
                    e.message("the text")
                )))
            }
        }
    }
}
