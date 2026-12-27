async function probeClose(ticket) {
    // The native side owns the deadline. An unavailable page cannot consent.
    const app = document.getElementById("app");
    const pending = app?.dataset.closePending !== "false";
    if (!pending) app.inert = true;
    try {
        const closing = await window.__TAURI__.core.invoke("confirm_close", {ticket, pending});
        if (closing) return;
    } catch {
        // Native timeout will show the warning even on a broken IPC channel.
    }
    if (!pending) app.inert = false;
}
