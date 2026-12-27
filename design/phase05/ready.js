// Benchmark instrumentation inserted only in the two CI staging directories.
(async () => {
  const frame = () => new Promise(requestAnimationFrame);
  while (!document.querySelector('#app .modulebar button:not(:disabled)')) await frame();
  await document.fonts.ready;
  await frame();
  window.phaseReady = performance.now();
  document.documentElement.dataset.benchReady = "";
})();
