// Tauri registers listeners asynchronously. A window can close before registration finishes.
export function manageSubscriptions(
  registrations: Promise<() => void>[],
  onReady: () => void,
  onError: (error: unknown) => void,
) {
  const listeners = new Set<() => void>();
  let closed = false;
  const dispose = () => {
    closed = true;
    for (const stop of listeners) stop();
    listeners.clear();
  };
  void Promise.all(registrations.map(async registration => {
    const stop = await registration;
    if (closed) stop();
    else listeners.add(stop);
  })).then(() => {
    if (!closed) onReady();
  }).catch(error => {
    if (closed) return;
    dispose();
    onError(error);
  });
  return dispose;
}
