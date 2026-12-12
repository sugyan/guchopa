//! The functions that the WebAssembly module exports to JavaScript.
//!
//! Each export hands its argument to the function of [`crate::api`] with
//! the same name and returns the answer as a plain JavaScript value: maps
//! are objects, lists are arrays, an optional field that has nothing to
//! say is left out, and an empty cell or a missing sign is `null`. An
//! error is thrown as a plain object `{ code, message }`, not as an
//! instance of `Error`.
//!
//! Hardly anything else happens here, so that everything else can be
//! tested without WebAssembly.

use serde_wasm_bindgen::{Deserializer, Serializer};
use wasm_bindgen::prelude::*;

use crate::api::{self, EngineError};

/// Runs once when the module is instantiated: from then on a panic, which
/// would be a defect of the engine, is reported on the console with its
/// message before the module traps.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

/// The serializer of every answer: values as `JSON.parse` would give them.
fn serializer() -> Serializer {
    Serializer::json_compatible()
}

/// Turns the answer of the engine into what the export returns or throws.
fn answer(result: Result<JsValue, EngineError>) -> Result<JsValue, JsValue> {
    result.map_err(|mut error| {
        // The reader of JavaScript values reports what it cannot read as
        // an `Error` of JavaScript, whose text starts with this word. The
        // message of the engine is the rest.
        if let Some(message) = error.message.strip_prefix("Error: ") {
            error.message = message.to_string();
        }
        serde::Serialize::serialize(&error, &serializer())
            .unwrap_or_else(|_| JsValue::from_str(&error.message))
    })
}

/// `generate(request: GenerateRequest): GenerateResult` of the engine
/// contract: makes the puzzle of a seed.
#[wasm_bindgen]
pub fn generate(request: JsValue) -> Result<JsValue, JsValue> {
    answer(api::serve_generate(
        Deserializer::from(request),
        &serializer(),
    ))
}

/// `hint(request: { puzzle: Puzzle; board: Board }): Hint` of the engine
/// contract: tells what to do next on a board.
#[wasm_bindgen]
pub fn hint(request: JsValue) -> Result<JsValue, JsValue> {
    answer(api::serve_hint(Deserializer::from(request), &serializer()))
}

/// `info(): EngineInfo` of the engine contract: tells what the engine is
/// and what it offers.
#[wasm_bindgen]
pub fn info() -> Result<JsValue, JsValue> {
    answer(api::serve_info(&serializer()))
}
