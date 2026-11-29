export function resolveUpdatesFocus<T extends { id: string }>(
  previous: T | null,
  isInContainer: (element: T) => boolean,
  findById: (id: string) => T | null,
): T | null {
  if (!previous) return null;
  // Retained local cards may contain controls without an HTML id.
  if (isInContainer(previous)) return previous;
  const replacement = previous.id ? findById(previous.id) : null;
  return replacement && isInContainer(replacement) ? replacement : null;
}
