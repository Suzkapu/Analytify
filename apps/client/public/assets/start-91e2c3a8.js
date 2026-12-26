// Gives the page the chosen colours before the first thing shows. The app itself loads too late for
// that. Has to be JavaScript in a file of its own, because the server's policy forbids it in the page.
// The number in the name belongs to the content, so a change needs the name that the test asks for.
try {
  const look = localStorage.getItem("analytify.start");
  if (look) {
    const style = document.createElement("style");
    style.textContent = look;
    document.head.append(style);
    const page = getComputedStyle(document.documentElement).getPropertyValue("--start-page");
    document.querySelector("meta[name=theme-color]").content = page.trim();
  }
} catch {
  // Without storage the page starts in the usual colours.
}

// Controls give way as soon as a finger lands on them. The browser waits until it has rested or left,
// and in the installed apps the way to the app and back comes on top. Inside a page the finger may
// only want to scroll, so there it gets a moment to move first.
{
  const AT_ONCE = ".top, .bottom, .layer, .toast";
  let waiting, held, since;
  const let_go = () => {
    clearTimeout(waiting);
    held?.removeAttribute("data-pressed");
    held = undefined;
  };
  const press = (control) => {
    held = control;
    since = performance.now();
    control.setAttribute("data-pressed", "");
  };
  addEventListener("pointerdown", (event) => {
    let_go();
    const control = event.target.closest?.("button:not(:disabled), a[href]");
    if (!control || !event.isPrimary || event.button) return;
    if (event.pointerType === "mouse" || control.closest(AT_ONCE)) press(control);
    else waiting = setTimeout(press, 60, control);
  }, true);
  // Scrolling begins.
  addEventListener("pointercancel", let_go, true);
  // Even a short touch can be seen.
  addEventListener("pointerup", () => {
    clearTimeout(waiting);
    if (held) waiting = setTimeout(let_go, 100 - (performance.now() - since));
  }, true);
}
