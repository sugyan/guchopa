import { useId, type ReactNode, type Ref } from "react";
import type { Options, Settings } from "../app/options.js";
import type { Difficulty, Hand } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { handsInPlay } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";
import { Button } from "./Button.js";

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

interface Option<T extends string | number> {
  value: T;
  label: string;
  /** Drawn in place of the label, which then only names the option. */
  picture?: ReactNode;
}

interface ChoiceProps<T extends string | number> {
  legend: string;
  /** The name that groups the radio buttons; unique on the page. */
  name: string;
  options: readonly Option<T>[];
  value: T;
  onChange: (value: T) => void;
  /** The legend stands in the row of the options, not above it. */
  inline?: boolean;
  /** The options move together where that keeps them in one row. */
  dense?: boolean;
}

/** One choice among a few options, as a row of radio buttons that look like chips. */
function Choice<T extends string | number>({
  legend,
  name,
  options,
  value,
  onChange,
  inline = false,
  dense = false,
}: ChoiceProps<T>) {
  return (
    <fieldset
      className="guchopa-choice"
      data-inline={inline || undefined}
      data-dense={dense || undefined}
    >
      <legend className="guchopa-label">{legend}</legend>
      <div className="guchopa-choice-options">
        {options.map((option) => (
          <label
            key={option.value}
            className="guchopa-chip"
            title={option.picture === undefined ? undefined : option.label}
          >
            <input
              type="radio"
              name={name}
              checked={option.value === value}
              onChange={() => {
                onChange(option.value);
              }}
            />
            <span>
              {option.picture === undefined ? (
                option.label
              ) : (
                <>
                  <span className="guchopa-visually-hidden">{option.label}</span>
                  {option.picture}
                </>
              )}
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}

/** The hands of a game side by side, in the colour of the text around them. */
function HandRow({ hands, symbols }: { hands: readonly Hand[]; symbols: SymbolSet }) {
  return (
    <span className="guchopa-chip-hands" aria-hidden="true">
      {hands.map((hand) => (
        <span key={hand} className="guchopa-chip-hand">
          {symbols.hands[hand].render()}
        </span>
      ))}
    </span>
  );
}

/** So many sizes have room in one row of the form on a phone with chips of the usual width. */
const ROOMY_SIZES = 3;

/** Stands for "any difficulty" among the values of the difficulty choice. */
const ANY = "any";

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
export function GenerateForm({
  settings,
  options,
  onSettingsChange,
  seed,
  seedInvalid,
  onSeedChange,
  busy,
  status = null,
  error,
  onGenerate,
  onCancel,
  onHelp,
  symbols,
  messages,
  seedRef,
  generateRef,
}: GenerateFormProps) {
  const id = useId();
  const { app } = messages;
  // What stands under the seed field: one line at a time.
  const note = seedInvalid ? "invalid" : error === null ? "help" : "failure";
  const games = options.games.map((game) => {
    const hands = handsInPlay({ hands: game });
    return {
      value: game,
      label: app.gameName(hands.map((hand) => symbols.hands[hand].label)),
      picture: <HandRow hands={hands} symbols={symbols} />,
    };
  });

  return (
    <form
      className="guchopa-form"
      aria-labelledby={`${id}-title`}
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
      }}
    >
      <div className="guchopa-form-head">
        <h2 id={`${id}-title`} className="guchopa-form-title">
          {app.formTitle}
        </h2>
        <Button variant="quiet" onPress={onHelp}>
          {messages.help.title}
        </Button>
      </div>
      {options.games.length > 1 && (
        <Choice
          legend={app.game}
          name={`${id}-game`}
          options={games}
          value={settings.hands}
          inline
          onChange={(hands) => {
            onSettingsChange({ hands });
          }}
        />
      )}
      <Choice
        legend={app.size}
        name={`${id}-size`}
        options={options.sizes.map((size) => ({ value: size, label: app.sizeName(size) }))}
        value={settings.size}
        dense={options.sizes.length > ROOMY_SIZES}
        onChange={(size) => {
          onSettingsChange({ size });
        }}
      />
      <Choice
        legend={app.style}
        name={`${id}-style`}
        options={options.styles.map((style) => ({ value: style, label: app.styleName[style] }))}
        value={settings.style}
        onChange={(style) => {
          onSettingsChange({ style });
        }}
      />
      <Choice<Difficulty | typeof ANY>
        legend={app.difficulty}
        name={`${id}-difficulty`}
        options={[
          { value: ANY, label: app.anyDifficulty },
          ...options.difficulties.map((difficulty) => ({
            value: difficulty,
            label: messages.difficulty[difficulty],
          })),
        ]}
        value={settings.difficulty ?? ANY}
        onChange={(difficulty) => {
          onSettingsChange({ difficulty: difficulty === ANY ? null : difficulty });
        }}
      />
      <div className="guchopa-field">
        <label className="guchopa-label" htmlFor={`${id}-seed`}>
          {app.seed}
        </label>
        <input
          ref={seedRef}
          id={`${id}-seed`}
          className="guchopa-input"
          type="text"
          inputMode="numeric"
          autoComplete="off"
          spellCheck={false}
          placeholder={app.seedPlaceholder}
          value={seed}
          aria-invalid={seedInvalid || undefined}
          aria-describedby={`${id}-seed-${note}`}
          onChange={(event) => {
            onSeedChange(event.target.value);
          }}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
            event.preventDefault();
            if (!busy) onGenerate();
          }}
        />
        {note === "help" ? (
          <p key="help" id={`${id}-seed-help`} className="guchopa-field-help">
            {app.seedHelp}
          </p>
        ) : (
          // An alert that is new to the page is announced, also while the focus stays in the field.
          <p
            key={note}
            id={`${id}-seed-${note}`}
            className="guchopa-field-help"
            role="alert"
            data-invalid
          >
            {note === "invalid" ? app.seedInvalid : error}
          </p>
        )}
      </div>
      <div className="guchopa-form-actions">
        <Button ref={generateRef} variant="primary" busy={busy} onPress={onGenerate}>
          {busy ? app.generating : app.generate}
        </Button>
        {busy && <Button onPress={onCancel}>{messages.cancel}</Button>}
        {/* Always there, so that a text that appears in it is announced. */}
        <p className="guchopa-visually-hidden" role="status">
          {status}
        </p>
      </div>
    </form>
  );
}
