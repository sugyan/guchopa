/**
 * Calls a function that the host passed, if it passed one. An error that it
 * throws is reported like one that nobody caught and ends there, so that a
 * mistake of the host does not leave the input that led to the call half done.
 */
export function callHost<A extends unknown[]>(
  handler: ((...args: A) => void) | undefined,
  ...args: A
): void {
  try {
    handler?.(...args);
  } catch (error) {
    if (typeof reportError === "function") reportError(error);
    else console.error(error);
  }
}
