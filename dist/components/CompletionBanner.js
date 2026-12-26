import { Button } from "./Button.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/CompletionBanner.tsx
/**
* What the player sees once the board is solved: the title and the help
* that was used, with the button for another puzzle beside them where the
* banner is wide enough for both.
*/
function CompletionBanner({ messages, assists, onNewPuzzle }) {
	return /* @__PURE__ */ jsxs("div", {
		className: "guchopa-banner",
		children: [/* @__PURE__ */ jsxs("div", {
			className: "guchopa-banner-text",
			children: [/* @__PURE__ */ jsx("p", {
				className: "guchopa-banner-title",
				children: messages.solvedTitle
			}), assists !== void 0 && /* @__PURE__ */ jsx("p", {
				className: "guchopa-banner-detail",
				children: messages.solvedDetail(assists)
			})]
		}), onNewPuzzle !== void 0 && /* @__PURE__ */ jsx(Button, {
			variant: "primary",
			onPress: onNewPuzzle,
			children: messages.newPuzzle
		})]
	});
}
export { CompletionBanner };
