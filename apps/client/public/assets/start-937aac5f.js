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
