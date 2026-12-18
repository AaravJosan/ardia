((report, initial = false) => {
  if (window !== window.top || !/^(https?|file):$/.test(location.protocol)) return;
  const Observer = window.MutationObserver;
  const schedule = window.setTimeout;
  const iconRel = (rel) => /(^|\s)icon(\s|$)/i.test(rel || "");
  const icon = (node) => node.nodeName === "LINK" && iconRel(node.getAttribute("rel"));
  const usable = (link) => link.getAttribute("href")?.trim() && /^(https?:\/\/|data:image\/)/i.test(link.href);
  const start = () => {
    const head = document.head;
    if (!head) return;
    const current = () => {
      const links = head.querySelectorAll("link[rel]");
      for (let i = links.length - 1; i >= 0; i--) {
        if (icon(links[i]) && usable(links[i])) return links[i].href;
      }
      return "";
    };
    let previous = current();
    if (initial) {
      const reportPageIcon = (url) => {
        if (url) return report(url);
        const touch = head.querySelector('link[rel~="apple-touch-icon" i]');
        if (touch && usable(touch)) return report(touch.href);
        report(/^https?:$/.test(location.protocol) ? location.origin + "/favicon.ico" : "");
      };
      reportPageIcon(previous);
      window.addEventListener("pageshow", (event) => {
        if (event.persisted) reportPageIcon(current());
      });
    }
    let pending = false;
    let removed = false;
    new Observer((records) => {
      let touched = false;
      for (const record of records) {
        if (record.type === "childList") {
          if (Array.from(record.removedNodes).some(icon)) removed = true;
          if (Array.from(record.addedNodes).some(icon)) touched = true;
        } else if (record.target.nodeName === "LINK") {
          if (icon(record.target)) {
            touched = true;
            if (!usable(record.target)) removed = true;
          } else if (record.attributeName === "rel" && iconRel(record.oldValue)) removed = true;
        }
      }
      if (pending || (!touched && !removed)) return;
      pending = true;
      schedule(() => {
        pending = false;
        const url = current();
        if (initial || removed || !url || !previous || url === previous ||
            url.startsWith("data:") || previous.startsWith("data:")) report(url);
        previous = url;
        removed = false;
      }, 50);
    }).observe(head, { childList: true, subtree: true, attributes: true, attributeOldValue: true, attributeFilter: ["href", "rel"] });
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start, { once: true });
  else start();
})
