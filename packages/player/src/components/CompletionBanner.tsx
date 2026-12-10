import type { Messages } from "../messages.js";
import type { Assists } from "../state/types.js";
import { Button } from "./Button.js";

/** The properties of `CompletionBanner`. */
export interface CompletionBannerProps {
  messages: Messages;
  /** The help the player used, summed up under the title. */
  assists: Assists;
  /** Offers another puzzle when given. */
  onNewPuzzle?: (() => void) | undefined;
}

/** What the player sees once the board is solved. */
export function CompletionBanner({ messages, assists, onNewPuzzle }: CompletionBannerProps) {
  return (
    <div className="guchopa-banner">
      <p className="guchopa-banner-title">{messages.solvedTitle}</p>
      <p className="guchopa-banner-detail">{messages.solvedDetail(assists)}</p>
      {onNewPuzzle !== undefined && (
        <Button variant="primary" onPress={onNewPuzzle}>
          {messages.newPuzzle}
        </Button>
      )}
    </div>
  );
}
