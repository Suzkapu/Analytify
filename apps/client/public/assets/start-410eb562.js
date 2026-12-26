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

// Nobody loses their place. All of this happens in the page, because in the installed apps a question
// to the app would stop it for a moment.
{
  let place = 0;
  let holding;
  // Repeats a step with every picture, until it says that it is done or the person moves the page.
  const hold = (milliseconds, step) => {
    const mine = (holding = {});
    const end = performance.now() + milliseconds;
    const next = (now) => {
      if (holding === mine && now < end && !step(now)) requestAnimationFrame(next);
    };
    next(performance.now());
  };
  for (const kind of ["wheel", "pointerdown", "touchmove", "keydown"]) {
    addEventListener(kind, () => (holding = undefined), { capture: true, passive: true });
  }

  addEventListener("click", (event) => {
    place = scrollY;
    const { target } = event;
    if (!target.closest) return;

    // Someone who is already on a page wants to its top.
    if (target.closest("a[data-here]") && !(event.ctrlKey || event.metaKey || event.shiftKey || event.altKey)) {
      const still = matchMedia("(prefers-reduced-motion: reduce)").matches || document.querySelector(".less-motion");
      scrollTo({ top: 0, behavior: still ? "instant" : "smooth" });
    }

    // Opening details makes room beside the list or inside it, and a browser leads to the top. The
    // entry stays under the finger anyway.
    const entry = target.closest(".item .entry[aria-expanded]");
    if (entry) {
      // It shrinks a little while it is pressed, but its middle stays.
      const top = () => {
        const { y, height } = entry.getBoundingClientRect();
        return y + (height - entry.offsetHeight) / 2;
      };
      const before = top();
      hold(500, () => {
        const off = entry.isConnected ? top() - before : 0;
        if (Math.abs(off) > 0.5) scrollBy({ top: off, behavior: "instant" });
      });
    }

    // A button that disappears with its press would take the keyboard back to the start of the page.
    const button = target.closest("button, a");
    if (button && button === document.activeElement) {
      const around = [];
      for (let part = button.parentElement; part; part = part.parentElement) around.push(part);
      setTimeout(() => {
        if (button.isConnected || document.activeElement !== document.body) return;
        const rest = around.find((part) => part.isConnected && part.matches("section, main, .layer"));
        if (!rest) return;
        rest.tabIndex = -1;
        rest.focus({ preventScroll: true });
      }, 150);
    }
  }, true);

  // The search key of a phone has nothing left to do but to give the results its room.
  addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.isComposing && event.target.matches?.("input[enterkeyhint=search]")
      && matchMedia("(pointer: coarse)").matches) event.target.blur();
  }, true);

  // The installed apps name every change of the page here: a new one starts at its top, and the way
  // back leads to where the page was left. Its list may take a moment.
  const places = {};
  addEventListener("analytify-back", () => (place = scrollY), true);
  window.openPage = (from, to, back) => {
    places[from] = place;
    const goal = (back && places[to]) || 0;
    let since;
    hold(3000, (now) => {
      if (Math.abs(scrollY - goal) > 1) {
        since = undefined;
        scrollTo({ top: goal, behavior: "instant" });
      } else {
        since ??= now;
      }
      return now - since > 500;
    });
  };
}
