//! The functions that the WebAssembly module exports to JavaScript.
//!
//! Each export hands its argument to the function of [`crate::api`] with
//! the same name and returns the answer as a plain JavaScript value: maps
//! are objects, lists are arrays, an optional field that has nothing to
//! say is left out, and an empty cell or a missing sign is `null`. An
//! error is thrown as a plain object `{ code, message }`, not as an
//! instance of `Error`.
//!
//! A request is plain data, as `postMessage` delivers it. Before a request
//! is read, [`check`] makes sure of what the reader of JavaScript values
//! would get wrong: that the request is an object and no list, and that
//! reading it does not throw.
//!
//! Hardly anything else happens here, so that everything else can be
//! tested without WebAssembly.

use js_sys::{Array, Error, JSON, Reflect, Symbol};
use serde_wasm_bindgen::{Deserializer, Serializer};
use wasm_bindgen::prelude::*;

use crate::api::{self, EngineError};

/// What a request to generate is, for the message about anything else.
const GENERATE: &str = "a request to generate is an object with the fields rules, size and seed \
                        and, if wanted, difficulty and style";

/// What a request for a hint is, for the message about anything else.
const HINT: &str = "a request for a hint is an object with the fields puzzle and board";

/// What a request to solve is, for the message about anything else.
const SOLVE: &str = "a request to solve is an object with the field puzzle";

/// The serializer of every answer: values as `JSON.parse` would give them.
fn serializer() -> Serializer {
    Serializer::json_compatible()
}

/// Makes a panic, which would be a defect of the engine, show on the
/// console with its message before the module traps. Every export calls
/// this first; only the first call does anything.
fn report_panics() {
    console_error_panic_hook::set_once();
}

/// Checks what has to hold before the request of a call is read. `what`
/// says what a request is.
///
/// The reader takes anything that can be iterated for a map of pairs, so
/// a list, a `Map` and a `Set` are refused here, like every value that is
/// no object.
///
/// Reading a value can run code of the caller, a getter or the trap of a
/// proxy, and an exception from there would pass through the module and
/// leave its stack where it was; after some thousand of them the module
/// is of no use any more. So the request is written out as JSON once, by
/// JavaScript, which visits everything that the reader will visit, and an
/// exception from that comes back as a value.
fn check(request: &JsValue, what: &str) -> Result<(), EngineError> {
    let iterable = Reflect::has(request, &Symbol::iterator()).unwrap_or(true);
    if !request.is_object() || Array::is_array(request) || iterable {
        return Err(EngineError::invalid(what));
    }
    JSON::stringify(request).map(drop).map_err(|thrown| {
        let text = match thrown.dyn_ref::<Error>() {
            Some(error) => String::from(error.message()),
            None => thrown.as_string().unwrap_or_default(),
        };
        EngineError::invalid(format_args!(
            "reading the request threw an exception: {text}"
        ))
    })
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
        // Where the reader expects a map or a list and finds a number, a
        // text, a truth value or nothing, it passes on what JavaScript
        // says about looking for an iterator there.
        if error.message.starts_with("TypeError: ") {
            error.message = String::from(
                "a value of the request is a number, a text, a truth value or null \
                 where an object or a list belongs",
            );
        }
        serde::Serialize::serialize(&error, &serializer())
            .unwrap_or_else(|_| JsValue::from_str(&error.message))
    })
}

/// `generate(request: GenerateRequest): GenerateResult` of the engine
/// contract: makes the puzzle of a seed.
#[wasm_bindgen]
pub fn generate(request: JsValue) -> Result<JsValue, JsValue> {
    report_panics();
    answer(
        check(&request, GENERATE)
            .and_then(|()| api::serve_generate(Deserializer::from(request), &serializer())),
    )
}

/// `hint(request: { puzzle: Puzzle; board: Board }): Hint` of the engine
/// contract: tells what to do next on a board.
#[wasm_bindgen]
pub fn hint(request: JsValue) -> Result<JsValue, JsValue> {
    report_panics();
    answer(
        check(&request, HINT)
            .and_then(|()| api::serve_hint(Deserializer::from(request), &serializer())),
    )
}

/// `solve(request: { puzzle: Puzzle }): Hand[][]`: finds the solution of a
/// puzzle. The engine contract has the types of the values and no such
/// function, because the player gets the solution with its puzzle.
#[wasm_bindgen]
pub fn solve(request: JsValue) -> Result<JsValue, JsValue> {
    report_panics();
    answer(
        check(&request, SOLVE)
            .and_then(|()| api::serve_solve(Deserializer::from(request), &serializer())),
    )
}

/// `info(): EngineInfo` of the engine contract: tells what the engine is
/// and what it offers.
#[wasm_bindgen]
pub fn info() -> Result<JsValue, JsValue> {
    report_panics();
    answer(api::serve_info(&serializer()))
}
