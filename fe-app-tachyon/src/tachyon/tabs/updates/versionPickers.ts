import type { Tachyon } from '../../types';

export interface VersionPickerState {
  page: number;
  loading: boolean;
  error: string | null;
  releases: Tachyon.ComponentRelease[];
  request: number;
}

// Each open picker owns its own request generation; closing/reopening
// invalidates even a response for the same component and page.
export class VersionPickers {
  private readonly states = new Map<
    Tachyon.ComponentName,
    VersionPickerState
  >();

  get(component: Tachyon.ComponentName) {
    return this.states.get(component);
  }

  open(component: Tachyon.ComponentName) {
    const state: VersionPickerState = {
      page: 1,
      loading: false,
      error: null,
      releases: [],
      request: 0,
    };
    this.states.set(component, state);
    return state;
  }

  close(component: Tachyon.ComponentName) {
    this.states.delete(component);
  }

  clear() {
    this.states.clear();
  }

  // The backend owns release caching and channel selection. Do not retain
  // a second, unbounded cache in the browser across requests or mounts.
  async load(
    component: Tachyon.ComponentName,
    page: number,
    fetchPage: () => Promise<
      Tachyon.MethodResponse<Tachyon.ComponentRelease[]>
    >,
    messages: { unavailable: string; empty: string; failed: string },
    changed: () => void,
  ) {
    const request = this.begin(component, page);
    if (!request) return;
    const { state, current } = request;
    state.loading = true;
    state.releases = [];
    changed();
    try {
      const response = await fetchPage();
      if (!current()) return;
      if (!response.success) {
        state.error = response.error || messages.unavailable;
      } else if (!response.data || response.data.length === 0) {
        state.error = messages.empty;
      } else {
        state.releases = response.data;
      }
    } catch {
      if (current()) state.error = messages.failed;
    } finally {
      if (current()) {
        state.loading = false;
        changed();
      }
    }
  }

  begin(component: Tachyon.ComponentName, page: number) {
    const state = this.get(component);
    if (!state || !Number.isSafeInteger(page) || page < 1) return undefined;
    const generation = ++state.request;
    state.page = page;
    state.error = null;
    return {
      state,
      current: () =>
        this.get(component) === state && state.request === generation,
    };
  }
}
