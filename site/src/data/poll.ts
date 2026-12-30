// Asks again and again, but only while somebody can see the page. No React and
// no DOM here, so that it can be tried with fake timers.

export interface Visibility {
  isVisible(): boolean;
  /** Returns how to stop listening. */
  onChange(listener: () => void): () => void;
}

export const pageVisibility: Visibility = {
  isVisible: () => document.visibilityState === "visible",
  onChange: (listener) => {
    document.addEventListener("visibilitychange", listener);
    return () => document.removeEventListener("visibilitychange", listener);
  },
};

/**
 * Runs `task` at once, then `interval` milliseconds after each end. A hidden
 * page waits; when it is seen again it asks at once. `task` must not reject.
 * Returns how to stop.
 */
export function poll(task: () => Promise<void>, interval: number, visibility: Visibility): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let running = false;
  let stopped = false;

  const run = async () => {
    clearTimeout(timer);
    running = true;
    await task();
    running = false;
    if (!stopped && visibility.isVisible()) timer = setTimeout(run, interval);
  };

  const unsubscribe = visibility.onChange(() => {
    if (!visibility.isVisible()) clearTimeout(timer);
    else if (!running) void run();
  });
  void run();

  return () => {
    stopped = true;
    clearTimeout(timer);
    unsubscribe();
  };
}
