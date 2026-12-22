import { useEffect, useImperativeHandle, useRef } from "react";
import { classNames } from "./root.js";
import { jsx } from "react/jsx-runtime";
// src/components/Modal.tsx
/**
* A modal dialog, built on the native `<dialog>`: the browser keeps the
* focus inside, closes it on Escape and gives the focus back afterwards.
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
		return () => {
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
		onPointerDown: handlePointerDown,
		onClick: handleClick,
		children
	});
}
export { Modal };
