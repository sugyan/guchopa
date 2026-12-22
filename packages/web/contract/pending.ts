/*
 * The techniques that the player knows and that the engine of this branch
 * does not produce yet. The player is ahead of the engine by version 2 of
 * the ladder: its types, its reader of hints, its hint panel and the ladder
 * of its fixture engine have fourteen techniques, and the WebAssembly
 * module lists twelve.
 *
 * This is the one place that says so. The tests that hold the canned data
 * of the player to the engine leave these names out, and a test fails as
 * soon as the engine lists one of them. The list is emptied when the branch
 * gets the engine of version 2 of the ladder; this file and what reads it
 * can go then.
 */
import type { Technique } from "guchopa-player";

/** The names of the techniques that the module does not list yet. */
export const pendingTechniques: readonly Technique[] = ["last-pair", "group-count"];
