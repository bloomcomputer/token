export type CompareResult = -1 | 0 | 1;

/**
 * For use with Array#sort as the default comparator converts to
 * strings beforehand.
 *
 * Reference:
 * https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/sort
 */
export function compareFunc(a: number, b: number): CompareResult {
  if (a < b) {
    return -1;
  }

  if (a > b) {
    return 1;
  }

  return 0;
}
