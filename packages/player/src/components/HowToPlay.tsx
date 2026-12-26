import { useId, useRef } from "react";
import type { Rules } from "../engine/types.js";
import { helpRules } from "../help/rules.js";
import { defaultMessages, type Messages } from "../messages.js";
import { handsInPlay } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { Board } from "./Board.js";
import { Button } from "./Button.js";
import { Modal, type ModalHandle } from "./Modal.js";
import { classNames, Root, type Theme } from "./root.js";

/** The properties of `HowToPlay`. */
export interface HowToPlayProps {
  /** The game to explain. */
  rules: Rules;
  /** Whether the Check button is explained. Default: `true`. */
  checks?: boolean | undefined;
  /** Whether the Hint button is explained. Default: `true`. */
  hints?: boolean | undefined;
  /**
   * Whether the text says that rule violations are marked while the board is
   * filled, as a player with `ruleFeedback="live"` does. Default: `true`.
   */
  liveFeedback?: boolean | undefined;
  symbols?: SymbolSet | undefined;
  messages?: Messages | undefined;
  /** Used when the dialog is not rendered inside another component of the player. */
  theme?: Theme | undefined;
  /** The dialog was closed: by its button, the Escape key or a press outside. */
  onClose: () => void;
}

/**
 * A modal dialog that explains a game: its rules, each with a small picture
 * of a board, how hands are entered, with three hands also how notes are
 * written, and what the buttons for help do. Render it while it is open and
 * remove it in `onClose`.
 */
export function HowToPlay({
  rules,
  checks = true,
  hints = true,
  liveFeedback = true,
  symbols = handSymbols,
  messages = defaultMessages,
  theme,
  onClose,
}: HowToPlayProps) {
  const modal = useRef<ModalHandle>(null);
  const body = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const { help } = messages;
  const hands = handsInPlay(rules).map((hand) => symbols.hands[hand].label);
  const threeHands = rules.hands === 3;

  return (
    <Root theme={theme} className="guchopa-help-root">
      <Modal
        ref={modal}
        className={classNames("guchopa-help", threeHands && "guchopa-help-three")}
        labelledBy={titleId}
        // The text takes the focus, so that the keyboard can scroll it.
        initialFocus={body}
        onClose={onClose}
      >
        <h2 id={titleId} className="guchopa-dialog-title guchopa-help-title">
          {help.title}
        </h2>
        <div ref={body} className="guchopa-help-body" tabIndex={0}>
          <p>{help.goal(hands)}</p>
          <h3 className="guchopa-help-heading">{help.rulesTitle}</h3>
          <ol className="guchopa-help-rules">
            {helpRules(rules, symbols, messages).map(({ id, text, picture }) => (
              <li key={id} className="guchopa-help-rule">
                <p>{text}</p>
                <figure className="guchopa-help-picture">
                  <Board
                    className="guchopa-help-board"
                    puzzle={picture.puzzle}
                    cells={picture.cells}
                    marks={picture.marks}
                    interactive={false}
                    // The caption is the name of the picture, so it is not read a second time.
                    label={picture.caption}
                    symbols={symbols}
                    messages={messages}
                  />
                  <figcaption aria-hidden="true">{picture.caption}</figcaption>
                </figure>
              </li>
            ))}
          </ol>
          <h3 className="guchopa-help-heading">{help.playTitle}</h3>
          <p>{threeHands ? help.select : help.tap(hands)}</p>
          <p>{help.givens}</p>
          {threeHands && (
            <>
              <p>{help.notes(hands)}</p>
              <p>{help.autoCandidates}</p>
            </>
          )}
          <p>
            {help.keyboard(hands)}
            {threeHands && (
              <>
                {messages.sentenceGap}
                {help.notesKeyboard}
              </>
            )}
          </p>
          {(liveFeedback || checks || hints) && (
            <h3 className="guchopa-help-heading">{help.assistTitle}</h3>
          )}
          {liveFeedback && <p>{help.liveFeedback}</p>}
          {checks && <p>{help.check}</p>}
          {hints && (
            <p>
              {help.hint}
              {threeHands && (
                <>
                  {messages.sentenceGap}
                  {help.hintNotes}
                </>
              )}
            </p>
          )}
        </div>
        <div className="guchopa-dialog-actions guchopa-help-actions">
          <Button
            variant="primary"
            onPress={() => {
              modal.current?.close();
            }}
          >
            {help.close}
          </Button>
        </div>
      </Modal>
    </Root>
  );
}
