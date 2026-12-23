import { useId, useRef } from "react";
import { Button } from "./Button.js";
import { Modal } from "./Modal.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/ConfirmDialog.tsx
/**
* A modal question with two answers. Render it while the question is open
* and remove it in `onConfirm` and `onCancel`.
*/
function ConfirmDialog({ title, message, confirmLabel, cancelLabel, destructive = false, onConfirm, onCancel }) {
	const modal = useRef(null);
	const answer = useRef("cancel");
	const cancelButton = useRef(null);
	const confirmButton = useRef(null);
	const titleId = useId();
	const messageId = useId();
	const handleClose = () => {
		const given = answer.current;
		answer.current = "cancel";
		if (given === "confirm") onConfirm();
		else onCancel();
	};
	const close = (given) => {
		answer.current = given;
		modal.current?.close();
	};
	return /* @__PURE__ */ jsx(Modal, {
		ref: modal,
		labelledBy: titleId,
		describedBy: messageId,
		initialFocus: destructive ? cancelButton : confirmButton,
		onClose: handleClose,
		children: /* @__PURE__ */ jsxs("div", {
			className: "guchopa-dialog-body",
			children: [
				/* @__PURE__ */ jsx("h2", {
					id: titleId,
					className: "guchopa-dialog-title",
					children: title
				}),
				/* @__PURE__ */ jsx("p", {
					id: messageId,
					className: "guchopa-dialog-message",
					children: message
				}),
				/* @__PURE__ */ jsxs("div", {
					className: "guchopa-dialog-actions",
					children: [/* @__PURE__ */ jsx(Button, {
						ref: cancelButton,
						onPress: () => {
							close("cancel");
						},
						children: cancelLabel
					}), /* @__PURE__ */ jsx(Button, {
						ref: confirmButton,
						variant: destructive ? "danger" : "primary",
						onPress: () => {
							close("confirm");
						},
						children: confirmLabel
					})]
				})
			]
		})
	});
}
export { ConfirmDialog };
