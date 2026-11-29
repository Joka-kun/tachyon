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
