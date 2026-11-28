// backend.mjs: the HTML5 backend (CLAUDE.md 5.18). It shows the engine's
// current card as DOM elements and turns what the person does into
// messages and property changes.
//
// The engine never touches the page. After a script runs, the page asks it
// for a view (XtEngine.view()): the stack, the card, and the card's parts,
// each with its kind, reference, and properties. `describe` turns a view
// into plain element descriptions (no DOM, so Node.js tests can check it),
// and `render` builds the elements from them.
//
// Parts and their elements (presentation roles, CLAUDE.md section 8):
//   button      <button>, or a checkbox or radio button by its style
//   field       <textarea>, read-only when lockText is true
//   scrollbar   <input type="range">
//   image       <img> (its filename), or an empty frame
//   graphic     a <div> drawn with CSS: rectangle, roundRect, oval
//   group       a <div> holding its parts
//   part        a plain <div>
// Every part is placed by its rect, in card coordinates, and hidden when
// visible is false. Later parts are in front of earlier ones.

/** A rect property, "left,top,right,bottom", as numbers; zeros if bad. */
export function parseRect(text) {
  const n = String(text ?? "").split(",").map((v) => Number(v.trim()));
  if (n.length !== 4 || n.some((v) => !Number.isFinite(v))) return { left: 0, top: 0, width: 0, height: 0 };
  return { left: n[0], top: n[1], width: Math.max(0, n[2] - n[0]), height: Math.max(0, n[3] - n[1]) };
}

/**
 * A color property as CSS. Accepts the forms that need no engine help yet
 * (CLAUDE.md 5.22): `#rrggbb`, color names (CSS knows the X11 names), and
 * `r,g,b` or `r,g,b,a` with 0 to 255 values. Anything else gives "".
 */
export function cssColor(text) {
  const t = String(text ?? "").trim();
  if (t === "") return "";
  if (/^#[0-9a-f]{3,8}$/i.test(t) || /^[a-z ]+$/i.test(t)) return t.replace(/\s+/g, "");
  const n = t.split(",").map((v) => Number(v.trim()));
  if ((n.length === 3 || n.length === 4) && n.every((v) => Number.isFinite(v))) {
    const [r, g, b, a = 255] = n;
    return `rgb(${r} ${g} ${b} / ${a / 255})`;
  }
  return "";
}

const isTrue = (v) => String(v).toLowerCase() === "true";

/**
 * Turn a view into element descriptions. Each one has the part's `ref`
 * and `kind`, the HTML `tag`, its `box` (left, top, width, height, relative
 * to whatever holds it), whether it is `visible`, and what to show:
 * `label`, `text`, `checked`, `value`, `src`, `style` (extra CSS), and its
 * `children` for a group.
 */
export function describe(view) {
  const stackRect = parseRect(view?.stack?.props?.rect);
  return {
    card: {
      ref: view?.card?.ref ?? "",
      width: stackRect.width,
      height: stackRect.height,
      name: view?.card?.props?.name ?? "",
    },
    parts: (view?.parts ? Object.values(view.parts) : []).map((p) => describePart(p, 0, 0)),
  };
}

function describePart(part, originLeft, originTop) {
  const props = part.props ?? {};
  const r = parseRect(props.rect);
  const d = {
    ref: part.ref,
    kind: part.kind,
    name: props.name ?? "",
    box: { left: r.left - originLeft, top: r.top - originTop, width: r.width, height: r.height },
    visible: props.visible === undefined ? true : isTrue(props.visible),
    enabled: props.enabled === undefined ? true : isTrue(props.enabled),
    style: {},
  };
  const font = Number(props.textsize);
  if (Number.isFinite(font) && font > 0) d.style.fontSize = `${font}px`;
  if (props.textfont) d.style.fontFamily = props.textfont;
  switch (part.kind) {
    case "button": {
      const style = String(props.style ?? "standard").toLowerCase();
      const showName = props.showname === undefined ? true : isTrue(props.showname);
      d.label = props.label || (showName ? d.name : "");
      if (style === "checkbox" || style === "radiobutton") {
        d.tag = "label";
        d.input = style === "checkbox" ? "checkbox" : "radio";
        d.checked = isTrue(props.hilite);
      } else {
        d.tag = "button";
        d.pressed = isTrue(props.hilite);
      }
      d.autoHilite = props.autohilite === undefined ? true : isTrue(props.autohilite);
      break;
    }
    case "field":
      d.tag = "textarea";
      d.text = props.text ?? "";
      d.readOnly = isTrue(props.locktext);
      if (props.textalign) d.style.textAlign = props.textalign;
      if (isTrue(props.dontwrap)) d.style.whiteSpace = "pre";
      break;
    case "scrollbar":
      d.tag = "input";
      d.min = Number(props.startvalue ?? 0);
      d.max = Number(props.endvalue ?? 100);
      d.value = Number(props.thumbposition ?? 0);
      d.vertical = String(props.orientation ?? "").toLowerCase() === "vertical";
      break;
    case "image":
      d.tag = props.filename ? "img" : "div";
      if (props.filename) d.src = props.filename;
      break;
    case "graphic": {
      d.tag = "div";
      const style = String(props.style ?? "rectangle").toLowerCase();
      const line = Number(props.linesize ?? 1);
      d.style.border = `${Number.isFinite(line) ? line : 1}px solid ${cssColor(props.forecolor) || "currentColor"}`;
      const fill = cssColor(props.backcolor);
      if (fill) d.style.background = fill;
      if (style === "oval") d.style.borderRadius = "50%";
      if (style === "roundrect") d.style.borderRadius = "8px";
      break;
    }
    case "group":
      d.tag = "div";
      d.children = (part.parts ? Object.values(part.parts) : []).map((c) => describePart(c, r.left, r.top));
      break;
    default:
      d.tag = "div";
  }
  return d;
}

/**
 * Show a view in `container`, replacing what was there. `events` has
 * `send(ref, message)` and `set(ref, name, value)`, which the page wires
 * to the engine.
 */
export function render(container, view, events) {
  const { card, parts } = describe(view);
  container.replaceChildren(buildCard(container.ownerDocument, card, parts, events));
}

/** A card element holding its parts' elements. */
function buildCard(doc, card, parts, events) {
  const cardEl = doc.createElement("div");
  cardEl.className = "xt-card";
  cardEl.dataset.ref = card.ref;
  cardEl.style.width = `${card.width}px`;
  cardEl.style.height = `${card.height}px`;
  cardEl.addEventListener("click", (e) => {
    if (e.target === cardEl) events.send(card.ref, "mouseUp");
  });
  for (const part of parts) cardEl.append(build(doc, part, events));
  return cardEl;
}

// ----- the window manager (CLAUDE.md 5.23) ---------------------------------
//
// In a web page there is no window manager, so this backend is one. Each
// open stack is a window: a frame with a title bar around its current card.
// The screen is the element the windows are drawn in.

/** Title bar heights by mode; palettes have a slim one. */
const TITLE_HEIGHT = { palette: 20, default: 30 };
const BORDER = 1;

/**
 * The open stacks as window descriptions, in the order to draw them (back
 * to front): ordinary windows in their engine order, then palettes (always
 * above them), then a modal window last, above everything. `box` is the
 * frame's place on the screen; the stack's rect is its content area (the
 * card), as in LiveCode, so the frame sits around it.
 */
export function describeWindows(view) {
  const windows = (view?.windows ? Object.values(view.windows) : [])
    .filter((w) => w.visible === undefined || isTrue(w.visible))
    .map((w) => {
      const content = parseRect(w.rect);
      const mode = String(w.mode ?? "toplevel").toLowerCase();
      const title = TITLE_HEIGHT[mode] ?? TITLE_HEIGHT.default;
      return {
        ref: w.ref,
        mode,
        title: w.title ?? "",
        top: isTrue(w.top),
        content,
        titleHeight: title,
        box: {
          left: content.left - BORDER,
          top: content.top - title - BORDER,
          width: content.width + 2 * BORDER,
          height: content.height + title + 2 * BORDER,
        },
        card: { ref: w.card?.ref ?? "", width: content.width, height: content.height, name: w.card?.props?.name ?? "" },
        parts: (w.parts ? Object.values(w.parts) : []).map((p) => describePart(p, 0, 0)),
      };
    });
  const rank = (w) => (w.mode === "modal" ? 2 : w.mode === "palette" ? 1 : 0);
  // A stable sort keeps the engine's back-to-front order within each rank.
  return windows.map((w, i) => [w, i]).sort((a, b) => rank(a[0]) - rank(b[0]) || a[1] - b[1]).map(([w]) => w);
}

/**
 * Draw every open stack as a window in `container`, the screen. `events`
 * has `send` and `set` (as for `render`), and `focus(ref)`, `move(ref,
 * rect)`, and `close(ref)` for window actions.
 */
export function renderScreen(container, view, events) {
  const doc = container.ownerDocument;
  const windows = describeWindows(view);
  const modal = windows.findLast((w) => w.mode === "modal");
  const screen = doc.createElement("div");
  screen.className = "xt-screen";
  for (const w of windows) {
    if (w === modal) {
      // Dim everything behind a modal window; it takes no clicks.
      const shade = doc.createElement("div");
      shade.className = "xt-modal-shade";
      screen.append(shade);
    }
    const frame = buildWindow(doc, w, events);
    // Behind a modal window, windows can't be used until it closes.
    if (modal && w !== modal) frame.inert = true;
    screen.append(frame);
  }
  container.replaceChildren(screen);
}

function buildWindow(doc, w, events) {
  // Plain <div>s, so the hosting page's styles for <section> and <header>
  // never leak into the frame; ARIA roles say what they are.
  const frame = doc.createElement("div");
  frame.className = `xt-window xt-mode-${w.mode}${w.top ? " xt-top" : ""}`;
  frame.dataset.ref = w.ref;
  frame.setAttribute("role", w.mode === "modal" ? "dialog" : "region");
  frame.setAttribute("aria-label", w.title);
  if (w.mode === "modal") frame.setAttribute("aria-modal", "true");
  Object.assign(frame.style, {
    left: `${w.box.left}px`,
    top: `${w.box.top}px`,
    width: `${w.box.width}px`,
  });

  const bar = doc.createElement("div");
  bar.className = "xt-titlebar";
  bar.style.height = `${w.titleHeight}px`;
  const title = doc.createElement("span");
  title.className = "xt-title";
  title.textContent = w.title;
  const close = doc.createElement("button");
  close.type = "button";
  close.className = "xt-close";
  close.setAttribute("aria-label", `Close ${w.title}`);
  close.textContent = "×";
  close.addEventListener("pointerdown", (e) => e.stopPropagation());
  close.addEventListener("click", () => events.close(w.ref));
  bar.append(title, close);

  // A click anywhere on a window that is not in front brings it forward.
  frame.addEventListener("pointerdown", () => {
    if (!w.top) events.focus(w.ref);
  });
  dragByTitleBar(bar, frame, w, events);

  frame.append(bar, buildCard(doc, w.card, w.parts, events));
  return frame;
}

/**
 * Drag the window by its title bar. The frame moves with the pointer; when
 * the button is released the engine gets the new rect (and `moveStack`).
 */
function dragByTitleBar(bar, frame, w, events) {
  bar.addEventListener("pointerdown", (start) => {
    if (start.button !== 0) return;
    start.preventDefault();
    bar.setPointerCapture(start.pointerId);
    const x0 = start.clientX;
    const y0 = start.clientY;
    let dx = 0;
    let dy = 0;
    const onMove = (e) => {
      dx = Math.round(e.clientX - x0);
      dy = Math.round(e.clientY - y0);
      frame.style.left = `${w.box.left + dx}px`;
      frame.style.top = `${w.box.top + dy}px`;
    };
    const onUp = () => {
      bar.removeEventListener("pointermove", onMove);
      bar.removeEventListener("pointerup", onUp);
      if (dx !== 0 || dy !== 0) {
        const c = w.content;
        events.move(w.ref, `${c.left + dx},${c.top + dy},${c.left + dx + c.width},${c.top + dy + c.height}`);
      }
    };
    bar.addEventListener("pointermove", onMove);
    bar.addEventListener("pointerup", onUp);
  });
}

function build(doc, d, events) {
  const el = doc.createElement(d.tag);
  el.className = `xt-part xt-${d.kind}`;
  el.dataset.ref = d.ref;
  if (d.name) el.title = d.name;
  Object.assign(el.style, d.style, {
    left: `${d.box.left}px`,
    top: `${d.box.top}px`,
    width: `${d.box.width}px`,
    height: `${d.box.height}px`,
  });
  el.hidden = !d.visible;
  switch (d.kind) {
    case "button":
      if (d.input) {
        const input = doc.createElement("input");
        input.type = d.input;
        input.checked = d.checked;
        input.disabled = !d.enabled;
        el.append(input, doc.createTextNode(` ${d.label}`));
        input.addEventListener("click", async (e) => {
          e.preventDefault();
          // The engine owns the hilite: change it there, then send the click.
          if (d.autoHilite) {
            const on = d.input === "radio" ? true : !d.checked;
            await events.set(d.ref, "hilite", on ? "true" : "false");
          }
          events.send(d.ref, "mouseUp");
        });
      } else {
        el.type = "button";
        el.textContent = d.label;
        el.disabled = !d.enabled;
        if (d.pressed) el.classList.add("xt-hilite");
        el.addEventListener("click", () => events.send(d.ref, "mouseUp"));
      }
      break;
    case "field":
      el.value = d.text;
      el.readOnly = d.readOnly;
      el.disabled = !d.enabled;
      el.addEventListener("input", () => events.set(d.ref, "text", el.value));
      if (d.readOnly) el.addEventListener("click", () => events.send(d.ref, "mouseUp"));
      break;
    case "scrollbar":
      el.type = "range";
      el.min = String(d.min);
      el.max = String(d.max);
      el.value = String(d.value);
      el.disabled = !d.enabled;
      if (d.vertical) el.style.writingMode = "vertical-lr";
      el.addEventListener("change", () => events.set(d.ref, "thumbPosition", el.value));
      break;
    case "image":
      if (d.src) {
        el.src = d.src;
        el.alt = d.name;
      }
      el.addEventListener("click", () => events.send(d.ref, "mouseUp"));
      break;
    case "group":
      for (const child of d.children) el.append(build(doc, child, events));
      el.addEventListener("click", (e) => {
        if (e.target === el) events.send(d.ref, "mouseUp");
      });
      break;
    default:
      el.addEventListener("click", () => events.send(d.ref, "mouseUp"));
  }
  return el;
}
