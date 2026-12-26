import type { Messages } from "../messages.js";
import type { Assists } from "../state/types.js";
/** The properties of `CompletionBanner`. */
export interface CompletionBannerProps {
    messages: Messages;
    /** The help the player used, summed up under the title. Left out where none was offered. */
    assists?: Assists | undefined;
    /** Offers another puzzle when given. */
    onNewPuzzle?: (() => void) | undefined;
}
/**
 * What the player sees once the board is solved: the title and the help
 * that was used, with the button for another puzzle beside them where the
 * banner is wide enough for both.
 */
export declare function CompletionBanner({ messages, assists, onNewPuzzle }: CompletionBannerProps): import("react").JSX.Element;
