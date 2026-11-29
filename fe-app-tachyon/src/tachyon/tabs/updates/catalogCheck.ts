// Each card owns its state. Invalidating a pending check prevents a response
// from a previous mount from changing the current card or triggering a render.
export class CatalogCheck<T> {
  private generation = 0;
  loading = false;
  result: T | null = null;

  invalidatePending() {
    this.generation += 1;
    this.loading = false;
  }

  async run(
    load: () => Promise<T>,
    failure: T,
    changed: () => void,
  ): Promise<void> {
    if (this.loading) return;

    const generation = ++this.generation;
    this.loading = true;
    this.result = null;
    changed();

    let result: T;
    try {
      result = await load();
    } catch {
      result = failure;
    }

    if (generation !== this.generation) return;

    this.result = result;
    this.loading = false;
    changed();
  }
}
