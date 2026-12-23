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
//! would get wrong: that the request and every object that belongs into it
//! are plain objects and no lists, and that reading it does not throw.
//!
//! Hardly anything else happens here, so that everything else can be
//! tested without WebAssembly.

use js_sys::{Error, JSON, Reflect, Symbol};
use serde_wasm_bindgen::{Deserializer, Serializer};
use wasm_bindgen::prelude::*;

use crate::api::{self, EngineError};

/// What a request to generate is, for the message about anything else.
const GENERATE: &str = "a request to generate is a plain object, without a toJSON, with the fields \
                        rules, size and seed and, if wanted, difficulty and style";

/// What a request for a hint is, for the message about anything else.
const HINT: &str = "a request for a hint is a plain object, without a toJSON, with the fields \
                    puzzle and board";

/// What a request to solve is, for the message about anything else.
const SOLVE: &str = "a request to solve is a plain object, without a toJSON, with the field puzzle";

/// The places inside a request where an object belongs, as the fields that
/// lead there. The kinds of requests share one list: a field that a request
/// does not have is one that the reader refuses anyway.
const OBJECTS: [&[&str]; 5] = [
    &["rules"],
    &["puzzle"],
    &["puzzle", "rules"],
    &["puzzle", "signs"],
    &["board"],
];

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

/// Whether a value is an object as `JSON.parse` returns one: no function,
/// nothing that can be iterated, as a list, a `Map` and a `Set` can, and
/// nothing with a `toJSON`, which `JSON.stringify` would call instead of
/// reading the fields. An exception, as from a proxy that has been revoked,
/// comes back as a value.
fn is_plain(value: &JsValue) -> Result<bool, JsValue> {
    Ok(value.is_object()
        && !Reflect::has(value, &Symbol::iterator())?
        && !Reflect::get(value, &JsValue::from_str("toJSON"))?.is_function())
}

/// Checks what has to hold before the request of a call is read. `what`
/// says what a request is.
///
/// Where an object belongs, the reader takes anything that can be iterated
/// for a map of pairs, also a function. It looks into every pair without
/// asking what it is, so `[null]` in such a place throws right through the
/// module. So the request has to be a plain object, and so has every object
/// and every function at the places of [`OBJECTS`], where the reader itself
/// refuses all other values.
///
/// Reading a value can also run code of the caller, a getter or the trap of
/// a proxy. An exception that passes through the module leaves its stack
/// where it was; after some thousand of them the module is of no use any
/// more. So the request is written out as JSON once, by JavaScript, which
/// reads every field that the reader will read, and an exception from that
/// comes back as a value. This is enough for data. Code that answers in
/// another way the second time, or a list with a `toJSON`, can still throw
/// in the hands of the reader.
fn check(request: &JsValue, what: &str) -> Result<(), EngineError> {
    if !is_plain(request).map_err(|thrown| refusal(&thrown))? {
        return Err(EngineError::invalid(what));
    }
    JSON::stringify(request).map_err(|thrown| refusal(&thrown))?;
    for path in OBJECTS {
        let mut value = request.clone();
        for field in path {
            if value.is_object() {
                value = Reflect::get(&value, &JsValue::from_str(field))
                    .map_err(|thrown| refusal(&thrown))?;
            }
        }
        let is_other = !value.is_object() && !value.is_function();
        if !is_other && !is_plain(&value).map_err(|thrown| refusal(&thrown))? {
            return Err(EngineError::invalid(format_args!(
                "{} is no plain object: it is a list or can be iterated like one, is a \
                 function, or has a toJSON",
                path.join(".")
            )));
        }
    }
    Ok(())
}

/// The error for a request whose reading threw something.
fn refusal(thrown: &JsValue) -> EngineError {
    let text = match thrown.dyn_ref::<Error>() {
        Some(error) => String::from(error.message()),
        None => thrown.as_string().unwrap_or_default(),
    };
    EngineError::invalid(format_args!(
        "reading the request threw an exception: {text}"
    ))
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
