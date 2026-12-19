import "../styles/christmas.css";

const present = `
  <svg viewBox="0 0 64 56" aria-hidden="true">
    <path fill="#564378" opacity=".32" d="M2 52l29-7 32 5-19 4-39 1z"/>
    <path fill="#751e3b" d="M8 21l48-1-1 19-46 2z"/>
    <g class="snowman">
      <path fill="#fff9e8" d="M18 28q-1-12 14-14 16 0 15 16l-4 5H19z"/>
      <circle cx="32" cy="6" r="12" fill="#fffbee"/>
      <path fill="#d1c5dd" d="M34 18q10-5 7-16l3 1q2 13-10 15M43 34l-2-15q8 6 5 15z"/>
      <path fill="#317463" d="M20 14q11 5 23-1l2 5-7 2 5 7-5 2-5-9-14-1z"/>
      <path fill="#bc3344" d="M20 1q-1-12 10-11l15-2-4 6 3 7z"/>
      <path fill="#ee594b" d="M21-2q3-9 15-7l-8 7z"/>
      <path stroke="#fff9ef" stroke-width="4" stroke-linecap="round" d="M20 1l24-1"/>
      <circle cx="45" cy="-12" r="4" fill="#fff9ef"/>
      <g fill="#392332"><circle cx="27" cy="6" r="1.5"/><circle cx="36" cy="6" r="1.5"/></g>
      <path fill="#e37a24" d="M32 8l-1 4-10-3z"/>
    </g>
    <path fill="#ca3948" d="M8 24l48-2-2 28-22 3-22-3z"/>
    <path fill="#96283f" d="M43 25l13-3-2 28-12 2z"/>
    <path fill="#ee594b" d="M9 29l28 1-26 9 17-1-17 8z"/>
    <path fill="#ffd574" d="M23 25l10 1-1 27-9-1z"/>
    <g class="gift-lid">
      <path fill="none" stroke="#ffc054" stroke-width="5" stroke-linejoin="round" d="M30 19C3 17 16-5 30 19c12-27 31-10 0 0Z"/>
      <path fill="#af293d" d="M5 17l54-2-1 11-17 3-36-2z"/>
      <path fill="#e84942" d="M5 17l38 2-2 9-36-2z"/>
      <path fill="#ffda7c" d="M22 17l12 1-1 10-11-1z"/>
      <path fill="#fff3d1" d="M5 15l18 1-6 3H6zm34 3 11-4 9 1-6 3z"/>
    </g>
  </svg>`;

const fir = `
  <svg viewBox="0 0 90 115" aria-hidden="true">
    <path fill="#564378" opacity=".32" d="M1 111l38-12 50 8-20 6-38-1z"/>
    <path fill="#74483f" d="M41 86l10-1-2 23-8 1z"/>
    <path fill="#254c4e" d="M46 14L26 49l5-1-16 24 9-1L3 99l22-2-3 4 26-5 11 4-2-4 30 2-21-27 9 1-17-25 8 2z"/>
    <path fill="#447568" d="M42 24L24 56l13-5-15 21 13-3-22 23 27-7 7-43 8 1z"/>
    <path fill="#b1aec6" d="M45 18L23 48l16-5-20 20 28-10 22 9-17-20 13 4zM29 67L8 89l26-7 14 4 33 3-20-20z"/>
    <path fill="#fff2dc" d="M45 18L24 44l7-2-4 6 14-11 8 2 14 4zM36 47L18 66l14-2-6 5 17-8 12 3-6-9 17 5-11-9zM26 72L8 89l11-3-4 5 23-9 15 2-7-7 13 4-6-7 27 13-15-15-17 2-13-5z"/>
    <g class="tree-lights" fill="#b94c45">
      <path fill="#f4ae39" d="M45 2l4 9 10 1-8 7 2 10-8-5-9 5 2-10-7-7 10-1z"/>
      <circle cx="35" cy="45" r="3.4"/><circle cx="55" cy="52" r="3.3"/>
      <circle cx="43" cy="66" r="3.6"/><circle cx="26" cy="73" r="3"/>
      <circle cx="62" cy="70" r="3.2"/><circle cx="22" cy="91" r="3.4"/>
      <circle cx="46" cy="88" r="3.5"/><circle cx="71" cy="92" r="3"/>
    </g>
  </svg>`;

export function mountChristmas(hero: HTMLElement): () => void {
  const scene = document.createElement("div");
  scene.className = "christmas";
  scene.dataset.meadowKeepOut = "title";
  const greeting = document.createElement("span");
  greeting.className = "visually-hidden";
  greeting.setAttribute("role", "status");
  scene.append(greeting);

  function surprise(label: string, art: string, message: string) {
    const button = document.createElement("button");
    button.type = "button";
    button.title = label;
    button.setAttribute("aria-label", label);
    button.setAttribute("aria-pressed", "false");
    button.innerHTML = art;
    button.onclick = () => {
      const on = button.getAttribute("aria-pressed") !== "true";
      button.setAttribute("aria-pressed", String(on));
      greeting.textContent = on ? message : "";
    };
    scene.append(button);
  }

  surprise("Christmas present", present, "A snowman popped out of the present. Merry Christmas!");
  surprise("Christmas tree lights", fir, "The Christmas tree is glowing.");

  const narrow = matchMedia("(max-width: 820px)");
  function place() {
    const foot = narrow.matches && hero.querySelector(".hero-foot");
    if (foot) foot.before(scene);
    else hero.append(scene);
  }
  place();
  narrow.addEventListener("change", place);
  return () => {
    narrow.removeEventListener("change", place);
    scene.remove();
  };
}
