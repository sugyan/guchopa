import { useEffect, useImperativeHandle, useRef } from "react";
import { classNames } from "./root.js";
import { jsx } from "react/jsx-runtime";
// src/components/Modal.tsx
/**
* Closes a dialog on Escape. The browser would do that as well, but it does
* not mark the key as used, and code of the host that closes something of its
* own on Escape could not tell that this one was for the dialog.
*/
function closeOnEscape(dialog, event) {
	if (event.key !== "Escape" || event.defaultPrevented || !dialog.open) return;
	event.preventDefault();
	dialog.close();
}
/**
* A modal dialog, built on the native `<dialog>`: the browser keeps the
* focus inside and gives it back afterwards. The Escape key closes it.
* Render it while the dialog is open and remove it in `onClose`.
*/
function Modal({ labelledBy, describedBy, initialFocus, onClose, className, children, ref }) {
	const dialog = useRef(null);
	const closedByCleanup = useRef(false);
	useImperativeHandle(ref, () => ({ close() {
		dialog.current?.close();
	} }), []);
	useEffect(() => {
		const element = dialog.current;
		if (element === null) return;
		element.showModal();
		initialFocus?.current?.focus();
		const { body } = element.ownerDocument;
		const handleBodyKey = (event) => {
			if (event.target === body) closeOnEscape(element, event);
		};
		body.addEventListener("keydown", handleBodyKey);
		return () => {
			body.removeEventListener("keydown", handleBodyKey);
			if (!element.open) return;
			closedByCleanup.current = true;
			element.close();
		};
	}, [initialFocus]);
	const handleClose = () => {
		if (closedByCleanup.current) {
			closedByCleanup.current = false;
			return;
		}
		onClose();
	};
	const pressedBackdrop = useRef(false);
	const handlePointerDown = (event) => {
		pressedBackdrop.current = event.target === event.currentTarget;
	};
	const handleClick = (event) => {
		const began = pressedBackdrop.current;
		pressedBackdrop.current = false;
		if (began && event.target === event.currentTarget) dialog.current?.close();
	};
	return /* @__PURE__ */ jsx("dialog", {
		ref: dialog,
		className: classNames("guchopa-dialog", className),
		"aria-labelledby": labelledBy,
		"aria-describedby": describedBy,
		onClose: handleClose,
		onKeyDown: (event) => {
			closeOnEscape(event.currentTarget, event);
		},
		onPointerDown: handlePointerDown,
		onClick: handleClick,
		children
	});
}
export { Modal };
