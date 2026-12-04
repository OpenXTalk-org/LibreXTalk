// Timers that keep their time when nobody can see the page (TMR-6).
//
// A browser slows a hidden page's timers to about one a second, and macOS
// does the same to a desktop app whose window is covered. It doesn't slow a
// worker's, so a hidden page has a worker do the counting.

let worker;
let count = 0;
const waiting = new Map();

function startWorker() {
  if (worker !== undefined) return worker;
  worker = null;
  try {
    const code = "onmessage = (e) => setTimeout(() => postMessage(e.data[0]), e.data[1]);";
    const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
    worker = new Worker(url);
    worker.onmessage = (e) => waiting.get(e.data)?.();
  } catch {
    // No workers here: the page's own timers do, if slowly.
  }
  return worker;
}

/** Call `job` after `ms` milliseconds. Returns a function that cancels it. */
export function after(ms, job) {
  const id = ++count;
  const cancel = () => {
    clearTimeout(timer);
    waiting.delete(id);
  };
  const run = () => {
    cancel();
    job();
  };
  // The page's timer runs too, in case the worker can't start.
  const timer = setTimeout(run, ms);
  if (globalThis.document?.hidden && startWorker()) {
    waiting.set(id, run);
    worker.postMessage([id, ms]);
  }
  return cancel;
}
