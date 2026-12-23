import { type Ref } from "react";
import type { Options, Settings } from "../app/options.js";
import type { Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";
/** The properties of `GenerateForm`. */
export interface GenerateFormProps {
    /** The current choices, which are among the `options`. */
    settings: Settings;
    options: Options;
    /**
     * A choice was made, also while a puzzle is being generated. The owner
     * answers with new settings and the options that go with them.
     */
    onSettingsChange: (change: Partial<Settings>) => void;
    /** The text of the seed field. */
    seed: string;
    /** The text of the seed field was found not to be a seed. */
    seedInvalid: boolean;
    onSeedChange: (text: string) => void;
    /**
     * A puzzle is being generated: the Generate button is busy and Cancel is
     * offered. The settings and the seed can still be changed.
     */
    busy: boolean;
    /**
     * What to tell assistive technology about the request, which sees no
     * button change its label: for example that a puzzle is being generated,
     * once that has taken more than a moment.
     */
    status?: string | null | undefined;
    /** What went wrong with the last request. */
    error: string | null;
    /** The form was sent, by its button or with Enter in the seed field. */
    onGenerate: () => void;
    onCancel: () => void;
    /** The button that opens the rules of the game was pressed. */
    onHelp: () => void;
    symbols: SymbolSet;
    messages: Messages;
    /** The seed field, for the owner to move the focus to. */
    seedRef?: Ref<HTMLInputElement> | undefined;
    /** The button that sends the form, for the owner to move the focus to. */
    generateRef?: Ref<HTMLButtonElement> | undefined;
}
/**
 * The form that asks for a puzzle: the game when there is more than one, the
 * size, the clue style, the difficulty and an optional seed. The games are
 * told apart by pictures of their hands, which need less room than the names
 * and are what the board will show. It shows the
 * choices it is given and reports every change; `PuzzleApp` owns the state.
 * The form stays usable while a puzzle is being generated: nothing in it is
 * locked, and its height does not change with the Cancel button, which
 * shares a row with the button that sends the form. What went wrong with a
 * request takes the place of the help text under the seed field, so that
 * the button stays where it is and in view on a small screen.
 */
export declare function GenerateForm({ settings, options, onSettingsChange, seed, seedInvalid, onSeedChange, busy, status, error, onGenerate, onCancel, onHelp, symbols, messages, seedRef, generateRef, }: GenerateFormProps): import("react").JSX.Element;
