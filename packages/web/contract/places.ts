/*
 * A check of the places that a value of the engine names, for the tests of
 * this directory. It knows the shapes of the engine contract only as far as
 * a place goes: an object with a row and a column is a cell, or an edge if
 * it has a direction as well, and whatever is called `line` is a row or a
 * column. So it also sees the parts of a step that nothing else reads.
 */

/** Whether an object that names a row and a column lies on the board; an edge needs both of its ends. */
function onBoard(size: number, place: { row?: unknown; col?: unknown; dir?: unknown }): boolean {
  const inside = (index: unknown, last: number) =>
    typeof index === "number" && Number.isInteger(index) && index >= 0 && index <= last;
  return (
    inside(place.row, place.dir === "down" ? size - 2 : size - 1) &&
    inside(place.col, place.dir === "right" ? size - 2 : size - 1)
  );
}

/**
 * Everything in a value of the engine that names a place off a board of
 * the given size: a cell or an edge outside it, or a line that is not
 * exactly one row or one column of it. Each finding is the path to the
 * place inside the value, which starts with `path`.
 */
export function strays(size: number, value: unknown, path = "step"): string[] {
  if (Array.isArray(value)) {
    return value.flatMap((item, index) => strays(size, item, `${path}[${index}]`));
  }
  if (typeof value !== "object" || value === null) return [];
  const record = value as Record<string, unknown>;
  const found = Object.entries(record).flatMap(([key, item]) => {
    if (key !== "line") return strays(size, item, `${path}.${key}`);
    const line = item as Record<string, unknown>;
    const [name, ...rest] = Object.keys(line);
    const isLine =
      rest.length === 0 &&
      (name === "row" || name === "col") &&
      onBoard(size, { row: 0, col: 0, [name]: line[name] });
    return isLine ? [] : [`${path}.line`];
  });
  const isPlace = "row" in record && "col" in record;
  return isPlace && !onBoard(size, record) ? [...found, path] : found;
}
