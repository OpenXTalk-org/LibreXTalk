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

import { fontStack, pseudoFontsNow, scaledPx, setPseudoFonts } from "./fonts.mjs";
import { pagePicture, writePdf } from "./pdf.mjs";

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
/**
 * A field's tab stops (TBL-1) as positions: whole numbers by commas, a stop
 * less than the one before measured from it ("20,100,30" is 20, 100, 130).
 */
export function tabStops(text) {
  const stops = [];
  for (const item of String(text ?? "").split(",")) {
    const n = Math.round(Number(item.trim()));
    if (!item.trim() || !Number.isFinite(n) || n < 1) continue;
    const last = stops.at(-1) ?? 0;
    stops.push(n <= last ? last + n : n);
  }
  return stops;
}

/**
 * The columns the tab stops make across `width` pixels (TBL-1), each
 * `{ left, width }`: one before each stop, then the last column's width
 * repeated to the field's edge, as OpenXTalk does.
 */
export function tabColumns(stops, width) {
  const columns = [];
  let left = 0;
  for (const stop of stops) {
    columns.push({ left, width: stop - left });
    left = stop;
  }
  const step = columns.at(-1)?.width ?? 0;
  while (step > 0 && left < width && columns.length < 1000) {
    columns.push({ left, width: step });
    left += step;
  }
  return columns;
}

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
      ...cardColors(view?.card, view?.stack),
    },
    parts: (view?.parts ? Object.values(view.parts) : []).map((p) => describePart(p, 0, 0)),
  };
}

/** A gradient's settings from a view, or null if it isn't one. */
function gradientOf(value) {
  return value && typeof value === "object" && Object.keys(value).length ? value : null;
}

/** A pattern (PAT-3) as a CSS background, from the object's top left corner. */
const tiled = (p) => `url("${p.src}") 0 0 / ${Number(p.width)}px ${Number(p.height)}px repeat border-box`;

/** The button styles drawn (BTN-4), as HyperCard named them, lowercase. */
const BUTTON_STYLES = new Set(["standard", "transparent", "opaque", "rectangle", "roundrect", "shadow", "oval", "default"]);

/** A card's surface and text colors, and its light or dark look (THM-5). */
function cardColors(card, stack) {
  if (!card?.colors) return {};
  // GRD-5: the card's own backGradient, else its stack's.
  const gradient = gradientOf(card.props?.backgradient) ?? gradientOf(stack?.props?.backgradient);
  return { background: card.colors.backcolor, color: card.colors.forecolor, appearance: card.appearance, ...(gradient ? { gradient } : {}), ...(card.patterns?.backpattern ? { pattern: card.patterns.backpattern } : {}), ...(card.links ? { links: card.links } : {}) };
}

/**
 * An image shown turned (IMG-19): laid out at the size its picture has
 * unturned, about the middle of its rect, and turned there by CSS, so an
 * animated GIF goes on playing. `turn` is the engine's: the angle,
 * counterclockwise, that size, and the box it was turned in, which a rect
 * of another size stretches. What is outside the box is cut off.
 */
function turnImage(d, turn, r, originLeft, originTop) {
  const [angle, width, height, roomWidth, roomHeight] = String(turn).split(",").map(Number);
  if (![angle, width, height, roomWidth, roomHeight].every(Number.isFinite) || !r.width || !r.height) return;
  const [sx, sy] = [r.width / roomWidth, r.height / roomHeight];
  const [sin, cos] = [Math.sin((angle * Math.PI) / 180), Math.cos((angle * Math.PI) / 180)];
  d.box = { left: r.left - originLeft + (r.width - width) / 2, top: r.top - originTop + (r.height - height) / 2, width, height };
  d.style.transform = `scale(${sx}, ${sy}) rotate(${-angle}deg)`;
  if (d.draw) Object.assign(d.draw, { width, height });
  d.turned = { sin, cos, sx, sy, across: (Math.abs(width * cos) + Math.abs(height * sin)) * sx };
  const tall = Math.abs(width * sin) + Math.abs(height * cos);
  if (d.turned.across / sx <= roomWidth + 1 && tall <= roomHeight + 1) return;
  // The box's corners, turned back into the picture's own place.
  const [x, y] = [roomWidth / 2, roomHeight / 2];
  const corners = [[-x, -y], [x, -y], [x, y], [-x, y]].map(
    ([cx, cy]) => `${cx * cos - cy * sin + width / 2}px ${cx * sin + cy * cos + height / 2}px`,
  );
  d.style.clipPath = `polygon(${corners.join(", ")})`;
}

/**
 * A field's scrollbars (SCL-1): only those it has. A field that never set any
 * has none, as in OpenXTalk (maintainer, 2026-12-25: small one-line fields of
 * imported stacks showed one, their text a pixel too tall). The wheel and the
 * arrow keys still scroll the text.
 */
export function scrollbarCss(props) {
  const bar = (value) => (value === undefined ? null : isTrue(value));
  let v = bar(props.vscrollbar);
  const h = bar(props.hscrollbar);
  if (v === null && String(props.style ?? "").toLowerCase() === "scrolling") v = true;
  if (!v && !h) return { overflow: "auto", scrollbarWidth: "none" };
  return { overflowY: v ? "scroll" : v === false ? "hidden" : "auto", overflowX: h ? "scroll" : h === false ? "hidden" : "auto" };
}

/**
 * BKD-13: descriptions kept while a part is the very same object (BKD-7),
 * from the same corner. A card's view is described several times for each
 * redraw, and a step of scrolling changes one group of hundreds of parts.
 * Nothing may change one once it is made. One made with other pseudoFonts,
 * which a font may be named by (FNT-5), is made again.
 */
const keptParts = new WeakMap();
function describePart(part, originLeft, originTop) {
  const kept = keptParts.get(part);
  const fonts = pseudoFontsNow();
  if (kept?.fonts === fonts && kept.d.source.originLeft === originLeft && kept.d.source.originTop === originTop) return kept.d;
  const d = describePartAnew(part, originLeft, originTop);
  keptParts.set(part, { d, fonts });
  return d;
}

function describePartAnew(part, originLeft, originTop) {
  const props = part.props ?? {};
  const r = parseRect(props.rect);
  const d = {
    ref: part.ref,
    kind: part.kind,
    name: props.name ?? "",
    box: { left: r.left - originLeft, top: r.top - originTop, width: r.width, height: r.height },
    visible: props.visible === undefined ? true : isTrue(props.visible),
    enabled: props.enabled === undefined ? true : isTrue(props.enabled),
    // Shown when the pointer rests on it (TIP-1).
    toolTip: props.tooltip ?? "",
    // FOC-1, FOC-2: false when Tab is to pass it by; whether a ring shows
    // while it has the focus. Unset, the browser's own way.
    traversal: props.traversalon === undefined ? null : isTrue(props.traversalon),
    focusRing: props.showfocusborder === undefined ? true : isTrue(props.showfocusborder),
    style: {},
    // What it was made from, to draw it again at another size while it is
    // resized (EDM-6).
    source: { part, originLeft, originTop },
  };
  // Usable while the rest of its card is edited (EDM-3).
  if (isTrue(part.browse)) d.browse = true;
  // Selected as an object (SEL-8): its outline, in card coordinates.
  if (isTrue(part.selected) && d.visible) d.selected = { ...r, ref: part.ref, locked: isTrue(props.locklocation) };
  // EVT-21: grabbed by a mouseDown handler: it follows the pointer.
  if (isTrue(part.grabbed)) d.grabbed = true;
  const font = Number(props.textsize);
  // FNT-6: times the page's text scale, which undoes a browser's text zoom.
  if (Number.isFinite(font) && font > 0) d.style.fontSize = scaledPx(font);
  if (props.textfont) d.style.fontFamily = fontStack(props.textfont);
  switch (part.kind) {
    case "button": {
      const style = String(props.style ?? "standard").toLowerCase();
      const showName = props.showname === undefined ? true : isTrue(props.showname);
      // BTN-24: showName hides the label too, as in OpenXTalk; an option
      // menu's or a combo box's is the choice it shows, not a name.
      const choice = style === "menu" && ["option", "combobox"].includes(String(props.menumode ?? "pulldown").toLowerCase());
      d.label = showName || choice ? props.label || (showName ? d.name : "") : "";
      // BTN-16: where the label sits, once set; leftMargin makes room, as
      // for a picture at the left.
      const align = String(props.textalign ?? "").toLowerCase();
      if (["left", "center", "right"].includes(align)) d.style.textAlign = align;
      if (style === "menu" && align === "left" && Number(props.leftmargin ?? 4) !== 4) d.style.paddingLeft = `${Number(props.leftmargin)}px`;
      if (style === "menu") {
        // A menu button (CLAUDE.md 5.24): its items come parsed from the engine.
        d.menu = menuItems(part.menu);
        d.menuMode = String(props.menumode ?? "pulldown").toLowerCase();
        // MNU-49: a pulldown without a border is flat, a menubar's title.
        d.flatMenu = d.menuMode === "pulldown" && ((props.showborder !== undefined && !isTrue(props.showborder)) || (props.borderwidth !== undefined && Number(props.borderwidth) === 0));
        // Its menu is a stack (MNU-28), which the library opens.
        d.stackMenu = d.menuMode !== "tabbed" && Boolean(props.menuname);
        d.menuHistory = Number(props.menuhistory ?? 0);
        // BTN-13: how many items show before the list scrolls, for an
        // option menu or a combo box, as in OpenXTalk; others show all.
        d.menuLines = ["option", "combobox"].includes(d.menuMode) ? Number(props.menulines) || 0 : 0;
        d.tag = d.menuMode === "tabbed" || d.menuMode === "combobox" ? "div" : "button";
        // BTN-22: the mouse button that opens it; 0 is any.
        d.menuMouseButton = Number(props.menumousebutton ?? 0) || 0;
        // BTN-21: its name beside it, in room taken from its left.
        const titled = ["option", "combobox"].includes(d.menuMode) ? Number(props.titlewidth ?? 0) || 0 : 0;
        if (titled > 0) {
          const width = Math.min(titled, Math.max(0, d.box.width - 20));
          d.title = { text: showName ? d.name : "", width };
          d.box = { ...d.box, left: d.box.left + width, width: d.box.width - width };
        }
        // MNU-43: a combo box shows what was typed or chosen, which may be
        // nothing, so it falls back on neither its name nor its first item.
        if (d.menuMode === "combobox") {
          d.label = String(props.label ?? "");
          // A search field (SCH-1), whose icon is its iconPath (SCH-2).
          if (String(part.part ?? "").toLowerCase() === "searchfield") {
            d.search = true;
            if (part.pathBox) {
              const [x, y, w, h] = String(part.pathBox).split(",").map(Number);
              d.searchIcon = { path: String(props.iconpath), viewBox: `${x} ${y} ${w || 1} ${h || 1}` };
            }
          }
          d.autoComplete = String(props.autocomplete ?? "filter,highlight").toLowerCase().split(",").map((word) => word.trim());
        }
        if (d.menuMode === "option" && !props.label) {
          // An option menu shows its choice, or its first item.
          const first = d.menu.find((i) => !i.separator && i.depth === 0);
          d.label = d.menu.find((i) => i.line === d.menuHistory)?.label ?? first?.label ?? "";
        }
        break;
      }
      if (style === "checkbox" || style === "radiobutton") {
        d.tag = "label";
        d.input = style === "checkbox" ? "checkbox" : "radio";
        d.checked = isTrue(props.hilite);
        // BTN-18: the box shows only while it is hilited.
        d.hideBox = isTrue(props.showhilite) && !d.checked;
      } else {
        d.tag = "button";
        // How it is drawn (BTN-4); a style it doesn't know is standard.
        d.buttonStyle = BUTTON_STYLES.has(style) ? style : "standard";
        // The default button (BTN-6): HyperCard's default style, or the
        // default property, as OpenXTalk sets it. HyperCard's style always
        // has HyperCard's ring; the property gets the ring in a HyperCard
        // stack (HCAddressing true, `hcLook`), else the accent fill that
        // GNOME and macOS give the default button.
        d.isDefault = d.buttonStyle === "default" || isTrue(props.default);
        d.defaultRing = d.buttonStyle === "default" || (d.isDefault && isTrue(part.hcLook));
        // One that sets its own backColor keeps it.
        d.defaultFill = d.isDefault && !d.defaultRing && !props.backcolor;
        d.pressed = isTrue(props.hilite);
        // BTN-18: with hiliteFill false a hilited button keeps its face, and
        // its text takes the hiliteColor.
        d.keepFill = props.hilitefill !== undefined && !isTrue(props.hilitefill);
        d.filled = d.pressed && !d.keepFill;
        d.pushedIn = props.hiliteborder === undefined || isTrue(props.hiliteborder);
        // Its icon (ICN-1): the disabled or hilite one when it has one for
        // that state, else the plain one; the armed one shows while it is
        // pressed. Each is a data: address (BIN-9) or a Blob URL (IMG-23).
        const icons = part.icons ?? {};
        d.icon =
          (!d.enabled && icons.disabledicon) || (d.pressed && icons.hiliteicon) || (part.visited && icons.visitedicon) || icons.icon || "";
        d.armedIcon = d.icon && icons.armedicon ? icons.armedicon : "";
        // BTN-9: the icon while the pointer is over it; none at all once
        // showIcon is set false.
        d.hoverIcon = d.icon && icons.hovericon ? icons.hovericon : "";
        if (props.showicon !== undefined && !isTrue(props.showicon)) d.icon = d.armedIcon = d.hoverIcon = "";
        // BTN-10: where the icon sits against the label.
        const gravity = String(props.icongravity ?? "").toLowerCase();
        d.iconGravity = ["left", "right", "top", "bottom"].includes(gravity) ? gravity : "";
        // BTN-14: a menu item's armed look.
        d.armed = isTrue(props.armed);
        d.autoArm = isTrue(props.autoarm);
        d.armFill = isTrue(props.armfill);
        d.armBorder = props.armborder === undefined ? true : isTrue(props.armborder);
      }
      // BTN-11: a button of a family stays hilited when clicked.
      d.family = Number(props.family ?? 0) || 0;
      // BTN-12: the key that clicks it, and the modifiers it needs.
      d.accelKey = String(props.accelkey ?? "");
      d.accelMods = String(props.accelmods ?? "");
      // BTN-24
      d.mnemonic = Number(props.mnemonic) || 0;
      d.autoHilite = props.autohilite === undefined ? true : isTrue(props.autohilite);
      break;
    }
    case "field":
      d.tag = "textarea";
      d.text = props.text ?? "";
      // A styled field (STY-8): its runs, drawn as spans in an editable
      // block instead of a plain textarea.
      if (Array.isArray(part.runs) && part.runs.length) {
        d.tag = "div";
        d.runs = part.runs.map((r) => {
          const style = r.style ?? {};
          const text = String(r.text ?? "");
          // A link's message carries its linkText, else its own text.
          const isLink = style.linktext || /(^|,)link(,|$)/i.test(String(style.textstyle ?? ""));
          // STY-13: a run's own textStyle replaces the field's (`plain`
          // too), so the runs carry the field's, not the block around them:
          // an underline there couldn't be taken off one word.
          const css = runCss({ ...style, textstyle: style.textstyle || props.textstyle });
          return { text, css, link: isLink ? String(style.linktext || text) : null };
        });
      }
      // PAR-5: the settings of its lines, by number, over the field's own
      // firstIndent. A textarea can't indent one line, so a field with any
      // is drawn as a styled one, a block for each line.
      {
        const first = Number(props.firstindent) || 0;
        if (part.lines || (first && !part.scriptColors)) {
          d.tag = "div";
          d.runs ??= [{ text: d.text, css: {}, link: null }];
          // Settings for lines 1 to n with none left out come as a list,
          // which JavaScript counts from 0.
          const settings = (n) => (Array.isArray(part.lines) ? part.lines[n - 1] : part.lines?.[n]);
          d.lineCss = (n) => lineCss({ firstindent: first, ...settings(n) }, settings(n - 1) ?? {});
          d.lineMark = (n) => settings(n)?.marker;
        }
      }
      // A script, drawn in colors (IDE-8): the color of each kind of word.
      d.scriptColors = d.tag === "textarea" ? (part.scriptColors ?? null) : null;
      // Words and snippets are offered as it is typed (IDE-9); the colored
      // layer says where the caret is, so only with colors.
      d.completes = Boolean(d.scriptColors && props.xtcompletefor);
      d.readOnly = isTrue(props.locktext);
      // FLP-2: a line under each line of text, a line's height apart: the
      // textHeight while it is fixed, else 4/3 of the textSize, as the
      // engine gives it (TBL-4).
      d.showLines = isTrue(props.showlines);
      if (d.showLines) {
        const fixed = props.fixedlineheight === undefined || isTrue(props.fixedlineheight);
        const size = Number(props.textsize) || 12;
        d.lineHeight = (fixed && Number(props.textheight)) || Math.floor((size * 4) / 3);
        d.style.lineHeight = `${d.lineHeight}px`;
      }
      // FLP-3, FLP-4: Return on the last line goes on to the next field;
      // which way the text runs.
      d.autoTab = isTrue(props.autotab);
      d.textDirection = ["ltr", "rtl"].includes(String(props.textdirection ?? "").toLowerCase())
        ? String(props.textdirection).toLowerCase()
        : "auto";
      // FLP-1: the scrollbars' thickness, once set (an imported stack has it).
      d.scrollbarWidth = props.scrollbarwidth === undefined ? 0 : Number(props.scrollbarwidth) || 0;
      {
        // A list field (LFD-1) and a locked table (TBL-1, TBL-2): its lines
        // as rows, the chosen ones hilited, cut into cells at the tab
        // stops, with grid lines and a header row.
        const stops = tabStops(props.tabstops);
        const table = String(props.style ?? "").toLowerCase() === "table";
        const hGrid = isTrue(props.hgrid);
        const vGrid = isTrue(props.vgrid);
        const isList = isTrue(props.listbehavior) && d.readOnly;
        // An unlocked table's cells are edited one at a time (TBL-9).
        const editable = table && !d.readOnly;
        if (isList || editable || (d.readOnly && (stops.length || hGrid || vGrid || table))) {
          d.tag = "div";
          d.runs = null;
          d.scriptColors = null;
          const chosen = new Set(String(props.hilitedline ?? "").split(",").map((n) => Number(n.trim())));
          d.list = d.text.split("\n").map((text, i) => ({ text, hilited: chosen.has(i + 1) }));
          // An empty text has no rows; an editable table shows one to type in.
          if (d.text === "") d.list = editable ? [{ text: "", hilited: false }] : [];
          d.rows = {
            isList,
            // LFD-6: the sunken edge of its chosen lines.
            sunken: isList && isTrue(props.threedhilite) ? [props.bottomcolor || "", props.topcolor || ""] : null,
            editable,
            columns: stops.length ? tabColumns(stops, r.width) : null,
            align: String(props.tabalign ?? "").split(",").map((a) => a.trim().toLowerCase()),
            hGrid,
            vGrid,
            header: String(props.colnames ?? "") === "" ? null : String(props.colnames).split("\n"),
          };
        } else if (stops.length) {
          // An unlocked field keeps its textarea: tabs every first stop.
          d.style.tabSize = `${stops[0]}px`;
        }
      }
      // The line height while it is fixed (TBL-4).
      // With no textHeight it is 4/3 of the textSize, as in OXT; but styled
      // text with a size of its own in it keeps the room that needs (MRG-2).
      if (props.fixedlineheight === undefined || isTrue(props.fixedlineheight)) {
        const sized = d.runs?.some((run) => run.css.fontSize) || part.lines;
        const usual = sized ? 0 : Math.floor(((Number(props.textsize) || 12) * 4) / 3);
        const height = Number(props.textheight) || usual;
        if (height) d.style.lineHeight = `${height}px`;
      }
      if (props.textalign) d.style.textAlign = props.textalign;
      if (isTrue(props.dontwrap)) d.style.whiteSpace = "pre";
      Object.assign(d.style, scrollbarCss(props));
      d.noBars = d.style.scrollbarWidth === "none";
      d.scroll = part.scroll;
      // The field's own textStyle. Styled runs have it already (STY-13).
      if (props.textstyle && !part.runs?.length) Object.assign(d.style, runCss({ textstyle: props.textstyle }));
      break;
    case "scrollbar": {
      d.tag = "input";
      d.min = Number(props.startvalue ?? 0);
      d.max = Number(props.endvalue ?? 100);
      d.value = Number(props.thumbposition ?? 0);
      // SCB-3: its steps, OpenXTalk's shares of the range unless set, and
      // how much of the range its thumb covers, once a script said.
      const range = Math.abs(d.max - d.min);
      // SCB-6: its startValue, at the top or left, may be the larger one.
      d.reversed = d.min > d.max;
      if (d.reversed) [d.min, d.max] = [d.max, d.min];
      const given = (v) => (v === undefined || v === null || String(v).trim() === "" ? undefined : Number(v));
      d.line = given(props.lineincrement) ?? Math.max(range / 128, Math.min(1, range));
      d.page = given(props.pageincrement) ?? range / 8;
      d.thumbSize = given(props.thumbsize);
      if (d.thumbSize !== undefined) d.thumbSize = Math.min(range, Math.max(0, d.thumbSize));
      d.numberFormat = String(part.valueFormat ?? "").slice(1);
      // SCB-2: its shape says which way it goes, as in OXT.
      d.vertical = d.box.height >= d.box.width;
      // SCB-1: a standard scrollbar, a "scale" slider, or a "progress" bar.
      d.scrollStyle = ["scale", "progress"].includes(String(props.style ?? "").toLowerCase()) ? String(props.style).toLowerCase() : "scrollbar";
      // SCB-5: only a scale shows its value.
      d.showValue = d.scrollStyle === "scale" && isTrue(props.showvalue);
      // SCB-7: a scale's fill is its filled, which is its opaque (GRC-16).
      d.unfilled = d.scrollStyle === "scale" && props.opaque !== undefined && !isTrue(props.opaque);
      break;
    }
    case "image": {
      // The picture kept in the stack (a data: address from the engine,
      // BIN-9, or a Blob URL, IMG-23), else the file it names.
      let src = part.src || props.filename;
      // A QuickDraw picture's file no browser draws: fetched, and shown as
      // the PNG the engine makes of it (IMG-22).
      if (!part.src && /\.(pict|pct)$/i.test(String(props.filename ?? ""))) {
        d.pictFile = String(props.filename);
        d.filePaths = part.filePaths;
        src = "";
        d.tag = "img";
      } else {
        d.tag = src ? "img" : "div";
      }
      if (src) d.src = src;
      if (src && !part.src && part.filePaths) d.filePaths = part.filePaths;
      // Its own way of being drawn at another size (IMG-16); until a script
      // says, the browser's, which is smooth.
      if (props.resizequality === "normal") d.style.imageRendering = "pixelated";
      // A HyperCard card or background picture: clicks go through it to
      // the card, as the engine finds them (MHC-15).
      if (isTrue(props.hcpicture)) d.style.pointerEvents = "none";
      if (src && props.centerrect) d.center = String(props.centerrect).split(",").map(Number);
      // Its SVG is wanted as pixels of this size (DRW-4).
      if (isTrue(part.draw) && r.width > 0 && r.height > 0) d.draw = { src: part.drawSrc || src, width: r.width, height: r.height };
      if (src && part.turn) turnImage(d, part.turn, r, originLeft, originTop);
      break;
    }
    case "graphic": {
      d.tag = "div";
      const style = String(props.style ?? "rectangle").toLowerCase();
      const line = Number(props.linesize ?? 1);
      // The outline is the effective foreColor; the fill only a backColor
      // the graphic sets itself (an unfilled graphic shows what's behind).
      const stroke = part.colors?.forecolor || cssColor(props.forecolor) || "currentColor";
      d.style.border = `${Number.isFinite(line) ? line : 1}px solid ${stroke}`;
      // Or a pattern of its own (PAT-3), which the shapes below put in the
      // place of these colors.
      const fillTile = (props.backpattern && part.patterns?.backpattern) || null;
      const lineTile = part.patterns?.forepattern ?? null;
      const fill = fillTile ? "gray" : props.backcolor ? part.colors?.backcolor || cssColor(props.backcolor) : "";
      if (fill) d.style.background = fillTile ? tiled(fillTile) : fill;
      if (style === "oval") d.style.borderRadius = "50%";
      // Part of an oval (GRC-10): an arc counterclockwise from its angle,
      // or with a fill, a wedge with its edges drawn to the middle.
      const arc = Number(props.arcangle ?? 360);
      if (style === "oval" && Number.isFinite(arc) && arc < 360) {
        d.style.border = "0";
        d.style.background = "";
        d.style.borderRadius = "";
        d.style.overflow = "visible";
        d.shape = {
          style: "arc",
          start: Number(props.angle) || 0,
          arc: Math.max(0, arc),
          width: Number.isFinite(line) ? line : 1,
          stroke,
          fill,
          box: { width: r.width, height: r.height },
        };
      }
      if (style === "roundrect") d.style.borderRadius = `${Number(props.roundradius ?? 15) || 0}px`;
      // A browser's own dashed border picks its own lengths, so a dashed
      // box or oval is drawn as SVG too (GRC-31), as is one whose line has
      // a pattern, and a round one without smooth edges (GRC-34), which CSS
      // can't draw.
      const dashes = String(props.dashes ?? "").trim();
      const jagged = props.antialiased !== undefined && !isTrue(props.antialiased);
      if ((dashes || lineTile || (jagged && ["oval", "roundrect"].includes(style))) && !d.shape && !["line", "polygon", "curve", "regular"].includes(style) && !props.svgpath) {
        d.style.border = "0";
        d.style.background = "";
        d.style.borderRadius = "";
        d.style.overflow = "visible";
        d.shape = {
          style: style === "oval" ? "oval" : "box",
          radius: style === "roundrect" ? Number(props.roundradius ?? 15) || 0 : 0,
          width: Number.isFinite(line) ? line : 1,
          stroke,
          fill,
          box: { width: r.width, height: r.height },
        };
      }
      // Lines, polygons, curves, and regular polygons are drawn as SVG
      // inside the graphic's box (GRC-1): points come in card coordinates
      // and are drawn relative to the box.
      if (["line", "polygon", "curve", "regular"].includes(style)) {
        d.style.border = "0";
        d.style.background = "";
        d.style.overflow = "visible";
        const pieces = parsePoints(props.points, r.left, r.top);
        d.shape = {
          style,
          pieces,
          width: Number.isFinite(line) ? line : 1,
          stroke,
          fill,
          sides: Math.max(3, Math.round(Number(props.polysides ?? 4)) || 4),
          // Clockwise from 3 o'clock (GRC-10).
          angle: Number(props.angle) || 0,
          startArrow: isTrue(props.startarrow),
          endArrow: isTrue(props.endarrow),
          arrowSize: Math.max(0, Number(props.arrowsize ?? 3) || 0),
          box: { width: r.width, height: r.height },
        };
      }
      // An SVG path (GRC-3, GRC-5), whatever the style: its own numbers,
      // the box around them stretched to fill the graphic's rect.
      if (props.svgpath && part.pathBox) {
        const [bx, by, bw, bh] = String(part.pathBox).split(",").map(Number);
        const rule = String(props.fillrule ?? "none").toLowerCase();
        // Inside the rect less half the line, the room points leave (GRC-2),
        // so a path made from points draws where they did (GRC-7).
        const width = Number.isFinite(line) ? line : 1;
        const half = Math.max(0, Math.ceil(width / 2));
        // With no line, a path is a shape like an icon's: filled with the
        // foreColor unless it sets a backColor (GRC-8).
        const fillWith = fill || (width <= 0 ? stroke : "");
        d.style.border = "0";
        d.style.background = "";
        d.style.borderRadius = "";
        d.style.overflow = "visible";
        d.shape = {
          style: "path",
          path: String(props.svgpath),
          // A straight line across or down has no width or height: keep
          // the box at least 1, so the scaling stays finite.
          viewBox: [bx, by, bw || 1, bh || 1],
          width,
          stroke: width > 0 ? stroke : "none",
          fill: fillWith,
          // As large as fits, in the middle, or stretched (GRC-8).
          keepRatio: isTrue(props.maintainaspectratio),
          // Upside down, then turned clockwise (GRC-9); the engine's box is
          // the turned path's.
          flipped: isTrue(props.flipped),
          angle: Number(props.angle) || 0,
          fillRule: rule === "evenodd" ? "evenodd" : "nonzero",
          inset: half,
          box: { width: Math.max(0, r.width - 2 * half), height: Math.max(0, r.height - 2 * half) },
        };
      }
      // Handles on its points (EDM-12), in card coordinates, and its own
      // top left, to draw the shape again while one is dragged.
      // A small shape at each point (GRC-15), its 0,0 on the point; out of
      // the way while the points are edited.
      if (["polygon", "curve"].includes(d.shape?.style) && isTrue(props.markerdrawn) && String(props.editmode ?? "").toLowerCase() !== "polygon") {
        const pieces = parsePoints(props.markerpoints, 0, 0);
        const width = Number(props.markerlinesize ?? 1) || 0;
        if (pieces.length) {
          d.shape.marker = {
            path: pieces.map((pts) => `M${pts.map((p) => p.join(",")).join("L")}`).join(""),
            fill: isTrue(props.markerfilled) ? part.colors?.bordercolor || cssColor(props.bordercolor) || "currentColor" : "none",
            stroke: width > 0 ? part.colors?.hilitecolor || cssColor(props.hilitecolor) || "currentColor" : "none",
            width,
          };
        }
      }
      if (d.shape) {
        // GRC-31; an unlisted one is round, as at first.
        const one = (value, others) => (others.includes(value) ? value : "round");
        d.shape.cap = one(props.capstyle, ["butt", "square"]);
        d.shape.join = d.shape.style === "box" ? "miter" : one(props.joinstyle, ["bevel", "miter"]);
        d.shape.miter = Number(props.miterlimit) || 10;
        d.shape.dashes = dashes.split(",").join(" ");
        d.shape.jagged = jagged;
        // A path with neither line nor fill is filled as its line would be.
        const filling = fillTile ?? (d.shape.style === "path" && !fill && d.shape.width <= 0 ? lineTile : null);
        if (filling || lineTile) d.shape.tiles = { fill: filling, stroke: lineTile };
      }
      if (String(props.editmode ?? "").toLowerCase() === "polygon" && d.shape?.pieces) {
        d.editPoints = { points: parsePoints(props.points, 0, 0).flat(), left: r.left, top: r.top };
      }
      // Handles on its path (GRC-6), as the engine places them on the
      // card, and what it was made from, to describe it again while one
      // is dragged.
      if (String(props.editmode ?? "").toLowerCase() === "polygon" && d.shape?.style === "path" && part.pathHandles) {
        d.editPath = { handles: parsePathHandles(part.pathHandles), part, originLeft, originTop };
      }
      break;
    }
    case "part":
      d.tag = "div";
      // A player or a browser (PRT-11): a placeholder here; the element
      // itself lives in a layer redraws leave alone (syncEmbeds).
      // A webVideo (PLY-9) is a video site's own player in a frame.
      if (["player", "browser", "webvideo"].includes(part.part)) d.embed = { kind: part.part, props: { ...props }, filePaths: part.filePaths };
      // The Gradient Ramp Editor's stand-in (GRE-4): its stops and the
      // chosen one, drawn here.
      if (String(part.part).toLowerCase() === "gradientrampeditor") {
        d.ramp = { stops: parseRampStops(props.gradientstops), selected: Number(props.selectedstop) || 0 };
      }
      // The Piano Widget's port (PNO-10): its keys, drawn here.
      if (String(part.part).toLowerCase() === "piano") d.piano = pianoOf(props, part.colors ?? {});
      break;
    case "group": {
      d.tag = "div";
      // GRP-9: a group that scrolls past what it holds, which a browser's
      // own scrolling can't: what is in it is drawn moved instead.
      const free = [isTrue(props.unboundedhscroll) && !isTrue(props.hscrollbar), isTrue(props.unboundedvscroll) && !isTrue(props.vscrollbar)];
      const [scrollX, scrollY, scrollCount] = String(part.scroll ?? "0,0,0").split(",").map(Number);
      const left = r.left + (free[0] ? scrollX : 0);
      const top = r.top + (free[1] ? scrollY : 0);
      d.children = (part.parts ? Object.values(part.parts) : []).map((c) => describePart(c, left, top));
      // GRP-8: Tab stops once in it, and the arrows go through it.
      d.tabGroup = isTrue(props.tabgroupbehavior);
      // GRP-7: a group that keeps to a rect cuts off what reaches past it.
      if (free.includes(true) || isTrue(props.clipstorect) || (props.boundingrect && !isTrue(props.locklocation))) d.style.overflow = "clip";
      // SCL-3: a group with a scrollbar scrolls what is in it, and is put
      // back where it was after a redraw, as a field is.
      // SCL-4: with a scrollbarWidth of 0 it scrolls, by the wheel too, with
      // no bar to see, whether or not it has one.
      const unseen = props.scrollbarwidth !== undefined && Number(props.scrollbarwidth) === 0;
      if (isTrue(props.vscrollbar) || isTrue(props.hscrollbar) || unseen) {
        d.scrolls = true;
        d.scroll = part.scroll && `${free[0] ? 0 : scrollX},${free[1] ? 0 : scrollY},${scrollCount}`;
        d.free = free.includes(true) ? { x: free[0] ? scrollX : null, y: free[1] ? scrollY : null } : null;
        Object.assign(d.style, {
          overflowY: isTrue(props.vscrollbar) || unseen ? "scroll" : "hidden",
          overflowX: isTrue(props.hscrollbar) || unseen ? "scroll" : "hidden",
        });
        // A scrollbarWidth of its own, as a field's.
        d.scrollbarWidth = props.scrollbarwidth === undefined ? 0 : Number(props.scrollbarwidth) || 0;
        d.noBars = unseen;
        if (d.noBars) d.style.scrollbarWidth = "none";
      } else if (scrollCount && !free.includes(true)) {
        // SCL-5: with no scrollbar a script can scroll it all the same.
        d.scrolls = true;
        d.scroll = part.scroll;
        d.free = null;
        d.style.overflow = "hidden";
      }
      break;
    }
    default:
      d.tag = "div";
  }
  applyColors(d, part);
  placeText(d, props);
  d.effects = effectsFilter(props, d.box);
  Object.assign(d, blending(props));
  // GRD-5: a graphic's fill and line gradients; any other part's
  // backGradient, laid where its backColor is. Drawn for the rect in card
  // numbers, where the gradient's points are.
  {
    const fill = gradientOf(props.fillgradient) ?? gradientOf(props.backgradient);
    const stroke = part.kind === "graphic" ? gradientOf(props.strokegradient) : null;
    if (fill || stroke) d.gradients = { fill, stroke, box: { left: r.left, top: r.top, width: r.width, height: r.height } };
    if (d.textFill?.gradient) d.textFill.box = { left: r.left, top: r.top, width: r.width, height: r.height };
    // GRD-7: the handles of the gradient a graphic's editMode names.
    const mode = String(props.editmode ?? "").toLowerCase();
    const edited = part.kind === "graphic" && (mode === "fillgradient" ? "fill" : mode === "strokegradient" ? "stroke" : "");
    if (edited && d.gradients?.[edited]) d.gradientEdit = edited;
  }
  // A widget written in LiveCode Builder can't run here: a 50% gray box
  // stands where it would be (OXT-13).
  if (part.kind === "part" && !d.embed && !d.ramp && !d.piano && props.widgetkind) d.style.background = "#808080";
  return d;
}

/** The inks a browser can draw, as its blend modes (PRT-19). */
const INK_MODES = {
  blendplus: "plus-lighter",
  blendmultiply: "multiply",
  blendscreen: "screen",
  blendoverlay: "overlay",
  blenddarken: "darken",
  blendlighten: "lighten",
  blenddodge: "color-dodge",
  blendburn: "color-burn",
  blendhardlight: "hard-light",
  blendsoftlight: "soft-light",
  blenddifference: "difference",
  blendexclusion: "exclusion",
  // White in this mode turns what is under it to its opposite.
  reverse: "difference",
};

/**
 * How see-through a part is, and its ink (PRT-19): `opacity`, a blend mode,
 * and a filter on its own colors. The inks that only lay it over what is
 * under it, and the others a browser has no mode for, are drawn as they are.
 */
export function blending(props) {
  const ink = String(props.ink ?? "").toLowerCase();
  const level = Math.min(100, Math.max(0, Number(props.blendlevel) || 0));
  // These two leave what is under the part as it was.
  const solid = ink === "noop" || ink === "blenddst" ? 0 : 1 - level / 100;
  const filter = { reverse: "brightness(0) invert(1)", notsrccopy: "invert(1)" }[ink];
  return {
    ...(solid < 1 ? { opacity: solid } : {}),
    ...(INK_MODES[ink] ? { mix: INK_MODES[ink] } : {}),
    ...(filter ? { recolor: filter } : {}),
  };
}

/**
 * Draw with the engine's resolved colors (THM-5): each part's eight colors
 * come inherited or from the light or dark theme, as #RRGGBB[AA], so the
 * page never decides a color itself. `color-scheme` follows the part's
 * appearance, so native checkboxes, scrollbars, and carets match.
 */
function applyColors(d, part) {
  const c = part.colors;
  if (!c) return;
  const props = part.props ?? {};
  d.appearance = part.appearance;
  d.style.colorScheme = part.appearance;
  d.vars = {};
  switch (part.kind) {
    case "button":
      d.style.color = c.forecolor;
      d.style.accentColor = c.hilitecolor;
      // Tabs draw themselves from these (the tab strip has no face).
      d.vars["--xt-face"] = c.backcolor;
      d.vars["--xt-text"] = c.forecolor;
      d.vars["--xt-border"] = c.bordercolor;
      if (d.menuMode === "tabbed") break;
      if (!d.input) {
        d.style.background = d.filled ? c.hilitecolor : c.backcolor;
        d.style.borderColor = c.bordercolor;
        // What an autoHilite button shows while pressed (screen.css).
        d.vars["--xt-pressed"] = c.hilitecolor;
        // Its style leaves out what it doesn't draw (BTN-4): no border on a
        // transparent or opaque button, nothing behind a transparent or
        // oval one unless it is highlighted or sets its own backColor.
        const style = d.buttonStyle;
        if (style === "transparent" || style === "opaque") d.style.borderColor = "transparent";
        if ((style === "transparent" || style === "oval") && !d.filled && !props.backcolor && !(props.backpattern && part.patterns?.backpattern)) d.style.background = "transparent";
        // A button whose opaque is false draws nothing behind it, whatever
        // its backColor, as in OpenXTalk: a palette sets a hover color, then
        // opaque to false to take it away (BTN-5). An option menu keeps its
        // body and arrows (BTN-23), or a white label is lost on a white card.
        const optionMenu = d.menuMode === "option";
        if (props.opaque !== undefined && !isTrue(props.opaque) && !d.filled && !optionMenu) d.style.background = "transparent";
        if (d.keepFill) {
          d.vars["--xt-pressed"] = d.style.background;
          d.vars["--xt-hilite-text"] = c.hilitecolor;
        }
        dropShadow(d, props, c, style);
        // A combo box's text is on a field's ground (MNU-43): its own
        // backColor, or else lighter than the button's face, or darker in
        // dark mode.
        if (d.menuMode === "combobox") {
          d.vars["--xt-combo-ground"] = props.backcolor ? c.backcolor : part.appearance === "dark" ? `color-mix(in srgb, ${c.backcolor} 55%, #000000)` : "#ffffff";
        }
        // Like a menubar's title (MNU-21): flat, nothing behind it.
        if (d.flatMenu) {
          d.style.borderColor = "transparent";
          if (!d.filled) d.style.background = "transparent";
        }
      }
      break;
    case "field":
      d.style.background = c.backcolor;
      d.style.color = c.forecolor;
      d.style.borderColor = c.bordercolor;
      d.style.caretColor = c.forecolor;
      d.vars["--xt-selection"] = c.hilitecolor;
      d.vars["--xt-grid"] = c.bordercolor;
      // A field whose showBorder is false has no border, its text where it
      // was (MRG-2); one whose opaque is false shows what is behind it
      // (FDR-1), as a label in a palette needs.
      if (props.showborder !== undefined && !isTrue(props.showborder)) {
        d.style.border = "none";
      }
      if (props.opaque !== undefined && !isTrue(props.opaque)) d.style.background = "transparent";
      dropShadow(d, props, c, String(props.style ?? "").toLowerCase());
      break;
    case "scrollbar":
      // The system's accent color, as its own sliders have, unless the
      // slider sets a hiliteColor (SCB-7): the theme's is for selected
      // text. The system's comes as the focusColor, the ring's own color.
      d.ring = c.focuscolor;
      d.accent = props.hilitecolor ? c.hilitecolor : c.focuscolor || c.hilitecolor;
      break;
    case "group":
      // A group is see-through unless it sets its own backColor, and has
      // no visible edge unless it sets a borderWidth (BKD-4).
      d.style.color = c.forecolor;
      if (props.backcolor) d.style.background = c.backcolor;
      {
        // Its border only with showBorder (PRT-18): a group's is off unless
        // set, as in OpenXTalk, whatever its borderWidth (2 by default).
        const width = Number(props.borderwidth);
        const edged = isTrue(props.showborder) && Number.isFinite(width) && width > 0;
        if (edged) d.style.border = `${width}px solid ${c.bordercolor}`;
        // A see-through group takes no clicks in its empty space: they go
        // to what is beneath, as in OpenXTalk (GRP-3).
        d.clear = !props.backcolor && !edged;
      }
      if (props.backpattern && part.patterns?.backpattern) {
        d.style.background = tiled(part.patterns.backpattern);
        d.clear = false;
      }
      break;
  }
  // PAT-3: a button's or field's pattern, where its color would show; a
  // pressed button's is its hilitePattern.
  if (part.kind === "button" || part.kind === "field") {
    const tile = part.patterns?.[(part.kind === "button" ? d.filled : d.pressed) ? "hilitepattern" : "backpattern"];
    if (tile && d.style.background && d.style.background !== "transparent") d.style.background = tiled(tile);
  }
  patternedText(d, part);
  applyEdges(d, part, c);
}

/**
 * PAT-7 (2026-12-22): a field's or button's foregroundPattern fills its
 * text, as the OpenXTalk dictionary says it does on Unix (on Mac OS and
 * Windows it draws text in the color only; the page draws it everywhere,
 * maintainer 2026-12-22: text filled with patterns and gradients). Its own
 * foreGradient fills the text instead, when it has one (GRD-9: backGradient
 * the background, foreGradient the text). The text itself
 * is transparent, so the fill, a first background layer clipped to the
 * text, shows through it; text with its own color (a chunk's
 * foregroundColor) keeps it. The caret keeps the foreColor. A checkbox's
 * or radio button's label and a tab strip keep their color.
 */
function patternedText(d, part) {
  if (part.kind === "button" && (d.input || d.menuMode === "tabbed" || d.menu)) return;
  if (part.kind !== "button" && part.kind !== "field") return;
  // A gradient wins over a pattern (maintainer, 2026-12-22).
  const gradient = gradientOf(part.props?.foregradient);
  const tile = gradient ? null : part.patterns?.forepattern;
  if (!tile && !gradient) return;
  d.textFill = gradient ? { gradient } : { tile };
  d.style.color = "transparent";
}

/**
 * Lays a part's text fill (PAT-7, GRD-9) over what its background already
 * has, each layer keeping its own clip. Called again after gradients are
 * laid, since laying them replaces the background.
 */
function applyTextFill(doc, el) {
  const fill = el.xtTextFill;
  if (!fill) return;
  let layer;
  if (fill.tile) layer = `url("${fill.tile.src}") 0 0 / ${Number(fill.tile.width)}px ${Number(fill.tile.height)}px repeat`;
  else layer = `url("${gradientUrl(doc, fill.gradient, fill.box)}") 0 0 / 100% 100% no-repeat`;
  const face = el.style.background || el.style.backgroundColor || "transparent";
  const clips = el.style.backgroundClip || "border-box";
  el.style.background = `${layer}, ${face}`;
  el.style.backgroundClip = `text, ${clips}`;
  el.style.webkitBackgroundClip = el.style.backgroundClip;
}

/**
 * A control's edges (BTN-7, PRT-20), as OXT-Beyond draws them (observed
 * 2026-12-20): borderWidth wide; with threeD the topColor on the top and
 * left and the bottomColor on the bottom and right, the other way round on
 * a field, a group, and a pressed button, which look pushed in; without it
 * the borderColor. A pattern takes its color's place (PAT-6).
 *
 * A control nobody changed keeps this page's own look, where OXT's would
 * be beveled (PRT-20): a button or field has its edges drawn once it has
 * its own topColor or bottomColor, a pattern for them, or a borderWidth
 * other than 2. A rectangle button is always beveled.
 *
 * An image has edges whenever its showBorder is set (PRT-24, observed in
 * OXT-Beyond 2026-12-24), standing out as a button does. OXT draws a
 * player's pushed in, as a field's; not yet here, as a new player shows
 * its border and the IDE has no templatePlayer to make it flat (PRT-23).
 * A scrollbar has none: OXT draws it in the system's own look.
 */
function applyEdges(d, part, c) {
  const { kind } = part;
  const props = part.props ?? {};
  const tiles = part.patterns ?? {};
  if (!["button", "field", "group", "graphic", "image"].includes(kind)) return;
  // PRT-24: these are drawn with their edges whenever they show them.
  const always = kind === "graphic" || kind === "image";
  // These have shapes or looks of their own, with no edges in OXT either.
  if (kind === "button" && (d.input || d.menuMode || d.menu || ["roundrect", "oval"].includes(d.buttonStyle))) return;
  const box = { width: d.box.width, height: d.box.height };
  const rectangle = d.buttonStyle === "rectangle";
  const set = Number(props.borderwidth);
  const width = props.borderwidth !== undefined && Number.isFinite(set) && set >= 0 ? set : 2;
  const shown = props.showborder === undefined ? kind === "button" || kind === "field" : isTrue(props.showborder);
  const sized = width !== 2 && kind !== "group";
  const side = (color, pattern) => ({ color: c[color], tile: tiles[pattern] });
  let edges = null;
  let pressed = null;
  if (shown && isTrue(props.threed)) {
    if (always || rectangle || sized || props.topcolor || props.bottomcolor || tiles.toppattern || tiles.bottompattern) {
      const [light, dark] = [side("topcolor", "toppattern"), side("bottomcolor", "bottompattern")];
      const [up, down] = [[light, dark, dark, light], [dark, light, light, dark]];
      edges = kind === "field" || kind === "group" || (d.pressed && d.pushedIn) ? down : up;
      pressed = kind === "button" && !d.pushedIn ? up : down;
    }
  } else if (shown && (always || rectangle || sized || tiles.borderpattern)) {
    edges = pressed = Array(4).fill(side("bordercolor", "borderpattern"));
  }
  if (rectangle && !shown) d.style.borderColor = "transparent";
  const colors = (list) => list.map((e) => e.color).join(" ");
  if (edges && kind !== "graphic") {
    d.style.borderWidth = `${width}px`;
    d.style.borderStyle = "solid";
    d.style.borderColor = colors(edges);
    d.style.borderRadius = "0";
    if (kind === "button" && isTrue(props.threed) && width > 0) {
      d.bevel = true;
      d.vars["--xt-bevel-pressed"] = colors(pressed);
    }
  }
  if (kind === "graphic") {
    if (edges && width > 0) d.edgePicture = edgePicture(box, { edges, width });
    return;
  }
  // What CSS borders and shadows can't show is drawn as a picture over the
  // control's border and around it.
  const shadow = d.shadowOffset && usable(tiles.shadowpattern) ? { offset: d.shadowOffset, tile: tiles.shadowpattern } : null;
  const ring = kind !== "group" && d.focusRing && d.traversal !== false && usable(tiles.focuspattern) ? tiles.focuspattern : null;
  const patterned = edges && width > 0 && edges.some((e) => usable(e.tile));
  if (!shadow && !ring && !patterned) return;
  if (shadow) delete d.style.boxShadow;
  const over = { width, shadow, edges: patterned ? edges : null };
  d.framed = true;
  d.vars["--xt-frame"] = shadow || patterned ? edgePicture(box, over).image : "none";
  if (patterned) d.vars["--xt-frame-pressed"] = edgePicture(box, { ...over, edges: pressed }).image;
  if (ring) d.vars["--xt-frame-focus"] = edgePicture(box, { ...over, ring }).image;
}

/**
 * MRG-2 (observed in OXT-Beyond 9.7.1, 2026-12-26): how far in from its rect
 * a field's or button's text is: left, top, right, and bottom. It is the
 * margin, and what the borderWidth is over 2, shown or not; a field's text
 * is 4 pixels nearer its top and bottom than that.
 */
export function textRoom(kind, props) {
  const number = (value, other) => (String(value ?? "").trim() !== "" && Number.isFinite(Number(value)) ? Number(value) : other);
  const field = kind === "field";
  const all = number(props.margins, field ? 8 : 4);
  const border = number(props.borderwidth, 2) - 2;
  return ["left", "top", "right", "bottom"].map((side, i) => number(props[`${side}margin`], all) + border - (field && i % 2 ? 4 : 0));
}

/**
 * Put a field's or button's text where its margins say (MRG-2), within its
 * box (PRT-21): a browser makes no box smaller than its borders and padding,
 * so they shrink to the room there is. Menu buttons and those with an icon
 * have spacing of their own (screen.css).
 */
function placeText(d, props) {
  if (!["button", "field"].includes(d.kind)) return;
  if (d.input) {
    // The box, 13 pixels wide, then the margin twice, then the label.
    const [left, , right] = textRoom("button", { ...props, borderwidth: 2 });
    d.style.gap = `${Math.max(0, 2 * left)}px`;
    d.style.paddingRight = `${Math.max(0, right)}px`;
    return;
  }
  const { width, height } = d.box;
  const pixels = (value, usual) => (value === undefined ? usual : parseFloat(value) || 0);
  const wanted = pixels(d.style.borderWidth ?? d.style.border, 1);
  // Whole pixels: a browser rounds a border thinner than one up to one.
  const border = Math.min(wanted, Math.max(0, Math.floor(Math.min(width, height) / 2)));
  if (border < wanted) d.style.borderWidth = `${border}px`;
  const across = Math.max(0, width - 2 * border);
  const down = Math.max(0, height - 2 * border);
  if (d.menuMode || d.icon) {
    const sides = d.menuMode === "pulldown" ? 8 : 6;
    if (pixels(d.style.paddingLeft, sides) + sides > across) d.style.paddingLeft = d.style.paddingRight = `${Math.min(sides, across / 2)}px`;
    return;
  }
  let [left, top, right, bottom] = textRoom(d.kind, props).map((n) => Math.max(0, n - border));
  if (left + right > across) [left, right] = [left, right].map((n) => (n * across) / (left + right));
  if (d.kind === "button") {
    // A button's label is in the middle of what its margins leave, which
    // the difference between them says; a small button has room for no more.
    // Its formattedHeight has them whole.
    d.fullRoom = [top, bottom].map((n) => `${n}px`);
    [top, bottom] = [Math.max(0, top - bottom), Math.max(0, bottom - top)];
  } else {
    // The room below gives way to a line of text, or a field one line high
    // would scroll by it.
    d.fullRoom = [top, bottom].map((n) => `${n}px`);
    const line = parseFloat(d.style.lineHeight) || Math.ceil(((Number(props.textsize) || 12) * 4) / 3);
    bottom = Math.min(bottom, Math.max(0, down - top - line));
  }
  if (top + bottom > down) [top, bottom] = [top, bottom].map((n) => (n * down) / (top + bottom));
  // A list's rows are hilited from edge to edge, so the room is in them.
  if (d.rows) {
    d.vars["--xt-room-left"] = `${left}px`;
    d.vars["--xt-room-right"] = `${right}px`;
    d.rows.left = left;
    left = right = 0;
  }
  d.style.padding = [top, right, bottom, left].map((n) => `${n}px`).join(" ");
}

/** Can a pattern be put in an SVG picture, which loads nothing from elsewhere? */
const usable = (tile) => !!tile && String(tile.src).startsWith("data:");

/**
 * Edges, a shadow, and a focus ring (PAT-6) as one SVG picture, and as the
 * `border-image` that lays it over a control, outside its box as far as it
 * goes. Patterns start at the control's top left corner.
 */
function edgePicture({ width: w, height: h }, { edges, width, shadow, ring }) {
  const RING = 2;
  const off = shadow?.offset ?? 0;
  const before = Math.max(ring ? RING : 0, -off);
  const after = Math.max(ring ? RING : 0, off);
  const text = (v) => String(v).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");
  const defs = [];
  const paint = ({ color, tile }) => {
    if (!usable(tile)) return text(color ?? "none");
    const size = `width="${Number(tile.width)}" height="${Number(tile.height)}"`;
    defs.push(`<pattern id="p${defs.length}" patternUnits="userSpaceOnUse" x="0" y="0" ${size}><image href="${text(tile.src)}" ${size} preserveAspectRatio="none"/></pattern>`);
    return `url(#p${defs.length - 1})`;
  };
  const shape = (path, fill) => `<path d="${path}" fill="${fill}" fill-rule="evenodd"/>`;
  const rect = (l, t, r, b) => `M${l},${t}H${r}V${b}H${l}Z`;
  const shapes = [];
  // Only what the control itself doesn't cover, which may be see-through.
  if (shadow) {
    const covered = rect(Math.max(0, off), Math.max(0, off), w + Math.min(0, off), h + Math.min(0, off));
    shapes.push(shape(rect(off, off, w + off, h + off) + (Math.abs(off) < Math.min(w, h) ? covered : ""), paint(shadow)));
  }
  if (edges) {
    const n = Math.min(width, w / 2, h / 2);
    const [top, right, bottom, left] = edges.map(paint);
    shapes.push(
      shape(`M0,0H${w}L${w - n},${n}H${n}Z`, top),
      shape(`M${w},0V${h}L${w - n},${h - n}V${n}Z`, right),
      shape(`M0,${h}H${w}L${w - n},${h - n}H${n}Z`, bottom),
      shape(`M0,0V${h}L${n},${h - n}V${n}Z`, left),
    );
  }
  if (ring) shapes.push(shape(rect(-RING, -RING, w + RING, h + RING) + rect(0, 0, w, h), paint({ tile: ring })));
  const [all, tall] = [w + before + after, h + before + after];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${all}" height="${tall}" viewBox="${-before} ${-before} ${all} ${tall}" shape-rendering="crispEdges"><defs>${defs.join("")}</defs>${shapes.join("")}</svg>`;
  const url = `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
  return { url, image: `${url} 0 fill / 0 / ${before}px ${after}px ${after}px ${before}px stretch` };
}

/**
 * Show a view in `container`, replacing what was there. `events` has
 * `send(ref, message)` and `set(ref, name, value)`, which the page wires
 * to the engine.
 */
export function render(container, view, events) {
  setPseudoFonts(view?.pseudoFonts);
  const { card, parts } = describe(view);
  container.replaceChildren(buildCard(container.ownerDocument, card, parts, events));
}

/**
 * The room a button's or field's text needs, as "width,height" (MSR-1). The
 * control is built as it would be drawn, out of sight, and taken away again
 * before the browser draws. A field's width is its widest line as it wraps
 * now; its height is all its lines.
 */
export function measurePart(container, part) {
  const doc = container.ownerDocument;
  // Its own, not a kept one (BKD-13), as it is changed here.
  const d = describePartAnew({ ...part, props: { ...part.props, visible: "true" } }, 0, 0);
  if (d.kind === "field") {
    // A textarea can't say where its lines end, so its text is laid out as a
    // styled field's is.
    d.runs ??= [{ text: d.text, css: {}, link: null }];
    d.tag = "div";
  }
  const el = build(doc, d, {});
  // No scrollbars: a line too long for an unwrapped field would otherwise
  // get one, and where scrollbars take room its height would be counted.
  Object.assign(el.style, { visibility: "hidden", height: d.kind === "field" ? "auto" : "max-content", overflow: "hidden" });
  if (d.kind !== "field") el.style.width = "max-content";
  if (d.fullRoom) [el.style.paddingTop, el.style.paddingBottom] = d.fullRoom;
  (container.querySelector(".xt-card") ?? container).append(el);
  try {
    // `measureText` (MSR-2): the text alone, in the control's font, with no
    // margins or border.
    if (typeof part.measuretext === "string") {
      const s = doc.defaultView.getComputedStyle(el);
      const span = doc.createElement("span");
      Object.assign(span.style, {
        position: "absolute", visibility: "hidden", whiteSpace: "pre",
        font: s.font, letterSpacing: s.letterSpacing,
      });
      span.textContent = part.measuretext;
      el.after(span);
      try {
        // Layout pixels, as offsetWidth is: a zoomed card (WIN-33) doesn't change them.
        return `${span.offsetWidth},${span.offsetHeight}`;
      } finally {
        span.remove();
      }
    }
    if (d.kind !== "field") return `${el.offsetWidth},${el.offsetHeight}`;
    if (part.measurelines) return wrappedText(el, d.text);
    if (part.measurechar !== undefined) return charPlace(el, d.text, Number(part.measurechar));
    const range = doc.createRange();
    range.selectNodeContents(el);
    const lines = [...range.getClientRects()].filter((r) => r.width > 0);
    const s = doc.defaultView.getComputedStyle(el);
    const edges = ["paddingLeft", "paddingRight", "borderLeftWidth", "borderRightWidth"]
      .reduce((sum, name) => sum + (parseFloat(s[name]) || 0), 0);
    const text = lines.length
      ? Math.max(...lines.map((r) => r.right)) - Math.min(...lines.map((r) => r.left))
      : 0;
    // The space a line wraps at hangs past the edge and is counted too, but
    // wrapped text never needs more than the field's own width.
    const most = s.whiteSpace === "pre" ? Infinity : el.offsetWidth;
    // Its shadow is part of a field's rect (PRT-21).
    const shadow = Math.abs(d.shadowOffset ?? 0);
    return `${Math.min(Math.ceil(text + edges), most) + shadow},${el.offsetHeight + shadow}`;
  } finally {
    el.remove();
  }
}

/**
 * The rect of each character of a laid-out field's text, by its place in
 * the text. What is drawn has no line ends between lines that are elements
 * of their own, and has zero-width spaces the text hasn't, so the two are
 * followed side by side.
 */
function charRects(el, text) {
  const doc = el.ownerDocument;
  const places = [];
  const walker = doc.createTreeWalker(el, 4); // NodeFilter.SHOW_TEXT
  let at = 0;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    for (let i = 0; i < node.data.length && at < text.length; i++) {
      while (text[at] === "\n" && node.data[i] !== "\n") at++;
      if (node.data[i] === text[at]) places[at++] = [node, i];
    }
  }
  const range = doc.createRange();
  return (n) => {
    if (!places[n]) return null;
    const [node, i] = places[n];
    range.setStart(node, i);
    range.setEnd(node, i + 1);
    const rects = range.getClientRects();
    // At a wrap a character may have an empty rect on the row before too.
    return rects[rects.length - 1] ?? null;
  };
}

/** TXT-9: the text with a line end after each row, and two after a line. */
function wrappedText(el, text) {
  const rect = charRects(el, text);
  let start = 0;
  const lines = text.split("\n").map((line) => {
    const rows = [];
    let from = 0;
    while (from < line.length) {
      const first = rect(start + from);
      // The row's last character, found by halving what is left.
      let [low, high] = [from, line.length - 1];
      while (first && low < high) {
        const middle = Math.ceil((low + high) / 2);
        const r = rect(start + middle);
        if (!r || r.top < first.bottom - 1) low = middle;
        else high = middle - 1;
      }
      const end = first ? low + 1 : line.length;
      rows.push(end < line.length ? line.slice(from, end).replace(/ +$/, "") : line.slice(from));
      from = end;
    }
    start += line.length + 1;
    // A soft return ends a row by itself.
    return rows.join("\n").replace(/\v\n?/g, "\n");
  });
  return lines.join("\n\n");
}

/** SEL-21: where character `n` (from 0) is, from the field's top left. */
function charPlace(el, text, n) {
  const at = [...text].slice(0, n).join("").length;
  const rect = charRects(el, text);
  const box = el.getBoundingClientRect();
  // A zoomed card's rects are zoomed; a field's own places aren't.
  const zoom = box.width / el.offsetWidth || 1;
  const from = (x, y) => `${(x - box.left) / zoom},${(y - box.top) / zoom}`;
  if (at < text.length && text[at] !== "\n") {
    const r = rect(at);
    if (r) return from(r.left, r.top);
  }
  if (at > 0 && text[at - 1] !== "\n") {
    const r = rect(at - 1);
    if (r) return from(r.right, r.top);
  }
  // On an empty line: below the line before, at the left.
  const s = el.ownerDocument.defaultView.getComputedStyle(el);
  const line = parseFloat(s.lineHeight) || parseFloat(s.fontSize) * 1.25;
  let before = at - 1;
  while (before >= 0 && text[before] === "\n") before--;
  const r = before >= 0 ? rect(before) : null;
  const left = parseFloat(s.paddingLeft) + parseFloat(s.borderLeftWidth);
  const top = r ? (r.top - box.top) / zoom + line * (at - 1 - before) : parseFloat(s.paddingTop) + parseFloat(s.borderTopWidth) + line * at;
  return `${left},${top}`;
}

/** A card element holding its parts' elements. */
function buildCard(doc, card, parts, events, editing = false, creating = "", painting = "", creatingStyle = "") {
  const cardEl = doc.createElement("div");
  cardEl.className = "xt-card";
  cardEl.dataset.ref = card.ref;
  if (openShape?.ref === card.ref) {
    // Once this one is in its place.
    const shape = openShape;
    setTimeout(() => {
      if (openShape === shape && !shape.cardEl.isConnected) shape.finish();
    });
  }
  if (card.scroll) cardEl.dataset.scroll = card.scroll;
  // STY-10: the stack's link colors, else the global ones.
  if (card.links) {
    const { color, hilite, visited, underline } = card.links;
    if (color) cardEl.style.setProperty("--xt-link", color);
    if (hilite) cardEl.style.setProperty("--xt-link-hilite", hilite);
    if (visited) cardEl.style.setProperty("--xt-link-visited", visited);
    if (String(underline) === "false") cardEl.classList.add("xt-links-plain");
  }
  cardEl.style.width = `${card.width}px`;
  cardEl.style.height = `${card.height}px`;
  // CSS zoom, unlike a transform, also makes the room the card takes up
  // larger, so the frame fits it (WIN-32).
  if (card.scale) {
    cardEl.style.zoom = String(card.scale);
    cardEl.dataset.scale = String(card.scale);
  }
  // WIN-51: exactFit draws it taller or shorter than it is wide.
  if (card.stretch) {
    cardEl.style.transform = `scaleY(${card.stretch})`;
    cardEl.style.transformOrigin = "0 0";
    cardEl.dataset.stretch = String(card.stretch);
  }
  if (card.background) cardEl.style.background = card.background;
  if (card.pattern) cardEl.style.background = `${tiled(card.pattern)}, ${card.background || "transparent"}`;
  if (card.gradient) {
    const url = gradientUrl(doc, card.gradient, { left: 0, top: 0, width: card.width, height: card.height });
    if (url) cardEl.style.background = `url("${url}") 0 0 / 100% 100% no-repeat, ${card.background || "transparent"}`;
  }
  // EDT-3: where the group being edited is, as its parts aren't cut off there.
  if (card.editRect) {
    const [left, top, right, bottom] = card.editRect.split(",").map(Number);
    const outline = doc.createElement("div");
    outline.className = "xt-edit-rect";
    Object.assign(outline.style, {
      position: "absolute",
      boxSizing: "border-box",
      left: `${left}px`,
      top: `${top}px`,
      width: `${right - left}px`,
      height: `${bottom - top}px`,
      border: "1px dashed #8888",
      pointerEvents: "none",
    });
    cardEl.append(outline);
  }
  if (card.color) cardEl.style.color = card.color;
  if (card.appearance) cardEl.style.colorScheme = card.appearance;
  // Before edit mode's Option-press (EDM-13), which a double one replaces.
  addPointsOnLines(cardEl, card.ref, parts, events);
  if (painting) {
    paintWithMouse(cardEl, card.ref, painting, events);
  } else if (creating) {
    createWithMouse(cardEl, card.ref, events, creatingStyle);
  } else if (editing) {
    editWithMouse(cardEl, card.ref, events);
  } else {
    // The card's surface (EVT-13): a click on it, or on anything of it that
    // isn't a part (its picture), is the card's, as on an image.
    cardEl.addEventListener("click", (e) => {
      if (e.target.closest?.("[data-ref]") === cardEl) events.send(card.ref, "mouseUp");
    });
    // Dragging an image or link of the card lifts nothing out of it.
    cardEl.addEventListener("dragstart", (e) => {
      if (!e.target.closest?.(".xt-field")) e.preventDefault();
    });
    mouseMessages(cardEl, card.ref, events);
    dropMessages(cardEl, card.ref, events);
  }
  for (const part of parts) {
    const el = build(doc, part, events);
    // An inert element takes no clicks or keys: the card gets them.
    if ((editing || creating || painting) && !part.browse) el.inert = true;
    cardEl.append(el);
  }
  const [sx, sy] = (card.scroll ?? "0,0").split(",").map(Number);
  pointHandles(cardEl, card.ref, parts, sx, sy, editing, events);
  gradientHandles(cardEl, card.ref, parts, sx, sy, editing, events);
  pathHandles(cardEl, card.ref, parts, sx, sy, editing, events);
  for (const box of selectedBoxes(parts)) {
    const ants = doc.createElement("div");
    ants.className = "xt-selected";
    ants.setAttribute("aria-hidden", "true");
    Object.assign(ants.style, {
      left: `${box.left - sx - 2}px`,
      top: `${box.top - sy - 2}px`,
      width: `${box.width + 4}px`,
      height: `${box.height + 4}px`,
    });
    ants.dataset.for = box.ref;
    // Handles to resize it with (EDM-6).
    for (const side of editing && !box.locked ? HANDLES : []) {
      const handle = doc.createElement("div");
      handle.className = `xt-handle xt-handle-${side}`;
      handle.dataset.side = side;
      ants.append(handle);
    }
    cardEl.append(ants);
  }
  // An ink mixes with the card, and not with what is behind its window.
  if (cardEl.querySelector(".xt-mixes")) cardEl.style.isolation = "isolate";
  return cardEl;
}

/**
 * An object, or a whole card, built as it would be drawn, out of sight, as
 * a copy that needs nothing but the page's styles: for `snapshotPart` and
 * `printPages`. `what` is the engine's request (Host::snapshot).
 */
async function drawnCopy(container, what) {
  const doc = container.ownerDocument;
  const { card, parts } = describe({ ...what, parts: what.parts });
  const box = doc.createElement("div");
  box.style.cssText = "position: absolute; left: 0; top: 0; visibility: hidden; pointer-events: none;";
  (container.querySelector(".xt-card") ?? container).append(box);
  try {
    let drawn;
    if (what.card) {
      drawn = buildCard(doc, card, parts, {});
      for (const mark of drawn.querySelectorAll(".xt-selected, .xt-point, .xt-handlebars")) mark.remove();
    } else {
      // Alone, on nothing: as if no other object were there.
      drawn = doc.createElement("div");
      drawn.className = "xt-card";
      drawn.style.cssText = "position: absolute; left: 0; top: 0; background: none; overflow: visible;";
      const el = build(doc, { ...parts[0], visible: true }, {});
      if (!isTrue(what.effects)) el.style.filter = "";
      drawn.append(el);
    }
    // A card outside a window has a line around it, which moves all in it.
    Object.assign(drawn.style, { border: "0", borderRadius: "0", boxShadow: "none", margin: "0" });
    box.append(drawn);
    // Some pictures are set up once they have loaded (IMG-18).
    await Promise.all(
      [...drawn.querySelectorAll("img")]
        .filter((img) => !img.complete)
        .map((img) => new Promise((done) => ["load", "error"].forEach((how) => img.addEventListener(how, done, { once: true })))),
    );
    return await selfContained(doc, drawn);
  } finally {
    box.remove();
  }
}

/**
 * PRN-4: draw the job's pages, and open the browser's print dialog, where
 * the person chooses the printer or a PDF. The cards are drawn as on the
 * screen, not as pictures, so their text is sharp at any size. The pages
 * stay in the document, shown only on paper, until the dialog is done.
 * `print` opens the dialog where the page itself can't (PRN-7).
 * `job` is what the engine gives (Host::print), in points.
 */
export async function printPages(container, job, print) {
  const doc = container.ownerDocument;
  const list = (v) => Object.values(v ?? {});
  const [width, height] = job.paper.split(",").map(Number);
  const root = doc.createElement("div");
  root.id = "xt-print";
  const style = doc.createElement("style");
  // The cards have their own margins on the page, so the paper's are none.
  style.textContent = `@page { size: ${width}pt ${height}pt; margin: 0; }`;
  root.append(style);
  for (const page of list(job.pages)) {
    const sheet = doc.createElement("div");
    sheet.className = "xt-sheet";
    // A hair less than the paper, or rounding makes an empty page after it.
    Object.assign(sheet.style, { width: `${width}pt`, height: `${height - 0.5}pt` });
    for (const what of list(page.cards)) {
      const copy = await drawnCopy(container, what);
      // Not found in place of the card on the screen.
      for (const el of [copy, ...copy.querySelectorAll("[data-ref]")]) delete el.dataset.ref;
      const from = parseRect(what.region);
      const to = parseRect(what.rect);
      const frame = doc.createElement("div");
      frame.className = "xt-print-card";
      if (isTrue(job.borders)) frame.classList.add("xt-print-border");
      Object.assign(frame.style, { left: `${to.left}pt`, top: `${to.top}pt`, width: `${to.width}pt`, height: `${to.height}pt` });
      // From the card's pixels to points, which are 4/3 of CSS's pixels.
      const [across, down] = [(to.width * 4) / 3 / from.width, (to.height * 4) / 3 / from.height];
      copy.style.position = "absolute";
      copy.style.left = copy.style.top = "0";
      copy.style.transformOrigin = "0 0";
      copy.style.transform = `scale(${across}, ${down}) translate(${-from.left}px, ${-from.top}px)`;
      frame.append(copy);
      sheet.append(frame);
    }
    root.append(sheet);
  }
  doc.getElementById("xt-print")?.remove();
  doc.body.append(root);
  await Promise.all([...root.querySelectorAll("img")].map((img) => img.decode().catch(() => {})));
  const view = doc.defaultView;
  const title = doc.title;
  if (job.title) doc.title = job.title;
  view.addEventListener("afterprint", () => root.remove(), { once: true });
  try {
    await (print ?? (() => view.print()))();
  } finally {
    doc.title = title;
  }
  return "";
}

/** What `drawnCopy` gives, as a picture that can be drawn at any size. */
async function drawnPicture(container, what) {
  const doc = container.ownerDocument;
  const region = parseRect(what.region);
  const copy = await drawnCopy(container, what);
  // The styles, read from the page, so a bundled page works too.
  const styles = [...doc.styleSheets].map((sheet) => {
    try {
      return [...sheet.cssRules].map((rule) => rule.cssText).join("\n");
    } catch {
      return ""; // a sheet from elsewhere can't be read
    }
  });
  const style = doc.createElement("style");
  style.textContent = styles.join("\n");
  const page = doc.createElement("div");
  const look = doc.defaultView.getComputedStyle(container);
  // The region is brought to the corner here, and the canvas scales it:
  // WebKit draws HTML like this without the SVG's own transforms.
  const [right, bottom] = [region.left + region.width, region.top + region.height];
  page.style.cssText = `position: absolute; left: ${-region.left}px; top: ${-region.top}px; width: ${right}px; height: ${bottom}px; margin: 0; font: ${look.font}; color: ${look.color};`;
  const effects = doc.getElementById("xt-effects");
  page.append(style, ...(effects ? [effects.cloneNode(true)] : []), copy);
  // FNT-9: such a picture can't use the page's own fonts.
  const fonts = what.fontCss?.(copy.outerHTML);
  if (fonts) style.textContent = `${fonts}\n${style.textContent}`;
  // XML has no place for control characters, which a field may hold.
  const inside = new XMLSerializer().serializeToString(page).replace(/[\0-\x08\x0b\x0c\x0e-\x1f]/g, "");
  const markup =
    `<svg xmlns="http://www.w3.org/2000/svg" width="${region.width}" height="${region.height}">` +
    `<foreignObject x="0" y="0" width="${region.width}" height="${region.height}">${inside}</foreignObject></svg>`;
  const picture = new Image();
  picture.src = `data:image/svg+xml,${encodeURIComponent(markup)}`;
  await picture.decode();
  return { picture, hasPictures: /<img|url\(/.test(markup) };
}

/**
 * Draw on a canvas with `draw`, which uses pictures from `drawnPicture`.
 * WebKit draws the pictures inside them a little after the rest: then it is
 * done again, until nothing has changed for a while.
 */
async function drawSettled(canvas, draw, hasPictures) {
  draw();
  if (!hasPictures || !/Apple/.test(globalThis.navigator?.vendor ?? "")) return;
  let last = canvas.toDataURL();
  for (let same = 0, tries = 0; same < 4 && tries < 40; tries++) {
    await new Promise((done) => setTimeout(done, 50));
    draw();
    const now = canvas.toDataURL();
    same = now === last ? same + 1 : 0;
    last = now;
  }
}

/** How many pixels a PDF's pages have to a point: 216 to an inch (PRN-6). */
const PDF_SCALE = 3;

/**
 * PRN-6: the job's pages as a PDF file, each page a picture. `job` is as
 * for `printPages`, with what the file says of itself in `about`.
 */
export async function printPdf(container, job) {
  const doc = container.ownerDocument;
  const list = (v) => Object.values(v ?? {});
  const paper = job.paper.split(",").map(Number);
  const pages = [];
  // One page at a time, so only one page's pixels are in memory.
  for (const page of list(job.pages)) {
    const cards = [];
    for (const what of list(page.cards)) {
      cards.push({ ...(await drawnPicture(container, { ...what, fontCss: job.fontCss })), to: parseRect(what.rect) });
    }
    if (!cards.length) {
      pages.push(null);
      continue;
    }
    const canvas = doc.createElement("canvas");
    canvas.width = Math.round(paper[0] * PDF_SCALE);
    canvas.height = Math.round(paper[1] * PDF_SCALE);
    const c = canvas.getContext("2d", { willReadFrequently: true });
    if (!c) throw new Error("the page is too big to make");
    const draw = () => {
      c.setTransform(1, 0, 0, 1, 0, 0);
      c.fillStyle = "#ffffff";
      c.fillRect(0, 0, canvas.width, canvas.height);
      c.scale(PDF_SCALE, PDF_SCALE);
      for (const { picture, to } of cards) {
        c.drawImage(picture, to.left, to.top, to.width, to.height);
        if (isTrue(job.borders)) c.strokeRect(to.left - 0.5, to.top - 0.5, to.width + 1, to.height + 1);
      }
    };
    await drawSettled(canvas, draw, cards.some((card) => card.hasPictures));
    pages.push(await pagePicture(canvas));
  }
  const about = { ...(typeof job.about === "object" ? job.about : {}) };
  if (job.title && !Object.keys(about).some((k) => k.toLowerCase() === "title")) about.Title = job.title;
  return writePdf(paper, pages, about);
}

/**
 * An object, or a whole card, as a PNG file (SNP-1). It is built as it
 * would be drawn, out of sight, and written as an SVG that holds it and the
 * page's styles, which every browser can draw on a canvas (tried in Chrome,
 * Firefox 162, and WebKit, 2026-12-19). So it may be hidden, or on a card
 * that isn't shown. `what` is the engine's request (Host::snapshot).
 *
 * Players and browsers live in a layer of their own, and aren't in it.
 */
export async function snapshotPart(container, what) {
  const [width, height] = what.size.split(",").map(Number);
  const { picture, hasPictures } = await drawnPicture(container, what);
  const canvas = container.ownerDocument.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const c = canvas.getContext("2d", { willReadFrequently: true });
  const draw = () => {
    c.clearRect(0, 0, width, height);
    c.drawImage(picture, 0, 0, width, height);
  };
  await drawSettled(canvas, draw, hasPictures);
  const blob = await new Promise((done) => canvas.toBlob(done, "image/png"));
  if (!blob) throw new Error("the image is too big to make");
  return new Uint8Array(await blob.arrayBuffer());
}

/**
 * A copy of an element that needs nothing from outside it: what a person
 * typed is in its markup, and its pictures are `data:` addresses. One that
 * can't be read, from another site, is left out.
 */
async function selfContained(doc, el) {
  const copy = el.cloneNode(true);
  const all = (root, kind) => [...root.querySelectorAll(kind)];
  const pairs = (kind) => {
    const copies = all(copy, kind);
    return all(el, kind).map((from, i) => [from, copies[i]]);
  };
  for (const [from, to] of pairs("textarea")) to.textContent = from.value;
  for (const [from, to] of pairs("input")) {
    to.setAttribute("value", from.value);
    to.toggleAttribute("checked", from.checked);
  }
  for (const [from, to] of pairs("canvas")) {
    const img = doc.createElement("img");
    img.className = from.className;
    img.style.cssText = from.style.cssText;
    img.src = from.toDataURL();
    to.replaceWith(img);
  }
  await Promise.all(
    pairs("img").map(async ([from, to]) => {
      if (!from.src || from.src.startsWith("data:")) return;
      try {
        const bytes = await (await fetch(from.src)).blob();
        to.src = await new Promise((done, failed) => {
          const reader = new FileReader();
          reader.onload = () => done(reader.result);
          reader.onerror = failed;
          reader.readAsDataURL(bytes);
        });
      } catch {
        to.removeAttribute("src");
      }
    }),
  );
  return copy;
}

/**
 * A path's handles as the engine gives them (GRC-6): a line each,
 * "x,y,point" or "x,y,control,joined", the joined handles counted from 1.
 */
export function parsePathHandles(text) {
  return String(text ?? "")
    .split("\n")
    .filter((l) => l.trim())
    .map((line) => {
      const [x, y, kind, joined = ""] = line.split(",");
      return {
        at: [Number(x), Number(y)],
        control: kind === "control",
        joined: joined.split(" ").filter(Boolean).map((j) => Number(j) - 1),
      };
    });
}

/** The graphics with handles on their paths (GRC-6), in groups too. */
function withPaths(parts) {
  return parts.flatMap((d) => [...(d.editPath ? [d] : []), ...withPaths(d.children ?? [])]);
}

/**
 * Handles on a path whose graphic's editMode is polygon (GRC-6): a square
 * on each point, a circle on each control point, and a thin handlebar
 * from a control point to the points it belongs to. While one is dragged
 * the engine says what the path would be, and it is drawn here; on release
 * the engine sets it.
 */
function pathHandles(cardEl, cardRef, parts, sx, sy, editing, events) {
  const doc = cardEl.ownerDocument;
  const svgNS = "http://www.w3.org/2000/svg";
  for (const d of withPaths(parts)) {
    // The handlebars: one SVG over the card, under the handles.
    const bars = doc.createElementNS(svgNS, "svg");
    bars.setAttribute("class", "xt-handlebars");
    bars.dataset.for = d.ref;
    bars.setAttribute("aria-hidden", "true");
    cardEl.append(bars);
    const els = [];
    const place = (handles) => {
      bars.replaceChildren();
      handles.forEach((h, i) => {
        for (const j of h.joined) {
          const to = handles[j];
          if (!to) continue;
          const bar = doc.createElementNS(svgNS, "line");
          bar.setAttribute("x1", String(h.at[0] - sx));
          bar.setAttribute("y1", String(h.at[1] - sy));
          bar.setAttribute("x2", String(to.at[0] - sx));
          bar.setAttribute("y2", String(to.at[1] - sy));
          bars.append(bar);
        }
        const el = els[i];
        if (el) Object.assign(el.style, { left: `${h.at[0] - sx}px`, top: `${h.at[1] - sy}px` });
      });
    };
    d.editPath.handles.forEach((h, i) => {
      const handle = doc.createElement("div");
      handle.className = h.control ? "xt-point xt-control-point" : "xt-point";
      handle.dataset.for = d.ref;
      handle.dataset.index = String(i + 1);
      handle.setAttribute("aria-hidden", "true");
      handle.addEventListener("click", (e) => e.stopPropagation());
      if (!h.control) {
        curveOnDoubleClick(handle, cardRef, d.ref, i + 1, h.at, events);
        if (isSelectedPoint(d.ref, h.at)) handle.classList.add("xt-point-selected");
      }
      handle.addEventListener("pointerdown", (start) => {
        if (start.button !== 0) return;
        start.preventDefault();
        start.stopPropagation();
        handle.setPointerCapture(start.pointerId);
        const [x, y] = h.at;
        const z = zoomOf(handle);
        let to = [x, y];
        const onMove = (e) => {
          to = [Math.round(x + (e.clientX - start.clientX) / z), Math.round(y + (e.clientY - start.clientY) / z)];
          const made = events.pathPreview?.(cardRef, { control: d.ref, index: i + 1, x: to[0], y: to[1] }) ?? {};
          if (!made.svgpath) return;
          redrawPath(cardEl, d, made, editing, events);
          place(parsePathHandles(made.pathHandles));
        };
        const onUp = (e) => {
          handle.removeEventListener("pointermove", onMove);
          handle.removeEventListener("pointerup", onUp);
          handle.removeEventListener("pointercancel", onUp);
          if (e.type === "pointerup" && (to[0] !== x || to[1] !== y)) {
            if (isSelectedPoint(d.ref, [x, y])) selectedPoint = { control: d.ref, at: to };
            events.edit("point", cardRef, { control: d.ref, index: i + 1, x: to[0], y: to[1] });
          } else if (e.type === "pointerup") {
            clickedPoint(handle, d.ref, [x, y]);
          }
        };
        handle.addEventListener("pointermove", onMove);
        handle.addEventListener("pointerup", onUp);
        handle.addEventListener("pointercancel", onUp);
      });
      els.push(handle);
      cardEl.append(handle);
    });
    place(d.editPath.handles);
  }
}

/** Draw a path's graphic again as the engine says a drag would make it. */
function redrawPath(cardEl, d, made, editing, events) {
  const el = cardEl.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`);
  if (!el) return;
  const { part, originLeft, originTop } = d.editPath;
  const props = { ...part.props, svgpath: made.svgpath, rect: made.rect };
  const again = describePart({ ...part, props, pathBox: made.pathBox, pathHandles: "" }, originLeft, originTop);
  const shown = build(cardEl.ownerDocument, again, events);
  if (editing && !again.browse) shown.inert = true;
  el.replaceWith(shown);
}

/**
 * The point a double-click switched (GRC-13): its graphic and its place on
 * the card, where it stays when it is curved, so its handle, drawn anew,
 * is found again. Only the page keeps it; one point at a time.
 */
let selectedPoint = null;

function isSelectedPoint(control, at) {
  return !!selectedPoint && selectedPoint.control === control
    && Math.abs(selectedPoint.at[0] - at[0]) < 0.5 && Math.abs(selectedPoint.at[1] - at[1]) < 0.5;
}

/** A click that didn't move a point: a third click after the double-click
 *  deselects it (GRC-13). The first two of a double-click find it not yet
 *  selected, so they do nothing. */
function clickedPoint(handle, control, at) {
  if (!isSelectedPoint(control, at)) return;
  selectedPoint = null;
  handle.classList.remove("xt-point-selected");
}

/**
 * Option-double-click (Alt-double-click) on a point's handle (GRC-11): the
 * engine makes a straight point curved, or a curved one straight, and the
 * point is selected (GRC-13). A plain double-click changes nothing
 * (maintainer, 2026-12-05). A first click that doesn't move the point
 * leaves the handle where it is, so the browser sees both clicks.
 */
function curveOnDoubleClick(handle, cardRef, control, index, at, events) {
  handle.addEventListener("dblclick", (e) => {
    if (!e.altKey) return;
    e.stopPropagation();
    e.preventDefault();
    selectedPoint = { control, at: [...at] };
    handle.classList.add("xt-point-selected");
    events.edit("curve", cardRef, { control, index });
  });
}

/**
 * Whether a place on the screen is within `reach` of a line through
 * `points` (screen places, in order): the nearest place on any of its
 * segments (GRC-14).
 */
export function nearLine(points, x, y, reach) {
  for (let i = 1; i < points.length; i++) {
    const [ax, ay] = points[i - 1];
    const [bx, by] = points[i];
    const [dx, dy] = [bx - ax, by - ay];
    const length = dx * dx + dy * dy;
    const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / length));
    if (Math.hypot(ax + dx * t - x, ay + dy * t - y) <= reach) return true;
  }
  return false;
}

/** A drawn shape's line as places on the screen, every 2 pixels or so
 *  along it, found again when the element is drawn anew. */
const lineSamples = new WeakMap();

function screenLine(path) {
  const m = path.getScreenCTM?.();
  if (!m || typeof path.getTotalLength !== "function") return [];
  const key = `${m.a},${m.b},${m.c},${m.d},${m.e},${m.f}`;
  const kept = lineSamples.get(path);
  if (kept?.key === key) return kept.points;
  const length = path.getTotalLength();
  const steps = Math.max(8, Math.min(600, Math.ceil(length / 2)));
  const points = [];
  for (let i = 0; i <= steps; i++) {
    const p = path.getPointAtLength((length * i) / steps);
    // The point in the path's own numbers, placed on the screen.
    points.push([m.a * p.x + m.c * p.y + m.e, m.b * p.x + m.d * p.y + m.f]);
  }
  lineSamples.set(path, { key, points });
  return points;
}

/** Each card's Option-cursor check (GRC-14), for when Option goes down or
 *  up with the pointer still: the last place the pointer was. */
const optionCheck = new WeakMap();
const lastPointer = { x: -1, y: -1 };
const watchedDocs = new WeakSet();

/**
 * With Option (Alt) held (GRC-14), the cursor says what a double-click will
 * do: over a point, switch it between curve and corner; near a graphic's
 * line, within half its width and 4 pixels as the engine counts, add a
 * point. The page marks its root `xt-option` while Option is down, and a
 * card `xt-add-point` while the pointer is near such a line.
 */
function optionCursors(cardEl, parts) {
  const doc = cardEl.ownerDocument;
  const refs = [...withPoints(parts), ...withPaths(parts)].map((d) => d.ref);
  const check = (x, y, alt) => {
    let near = false;
    const over = doc.elementFromPoint(x, y);
    if (alt && cardEl.contains(over) && !over.closest(".xt-point")) {
      near = refs.some((ref) => {
        const path = cardEl.querySelector(`.xt-graphic[data-ref="${CSS.escape(ref)}"] path`);
        if (!path) return false;
        const width = Number(path.getAttribute("stroke-width")) || 1;
        return nearLine(screenLine(path), x, y, width / 2 + 4);
      });
    }
    cardEl.classList.toggle("xt-add-point", near);
  };
  optionCheck.set(cardEl, check);
  cardEl.addEventListener("pointermove", (e) => check(e.clientX, e.clientY, e.altKey));
  cardEl.addEventListener("pointerleave", () => cardEl.classList.remove("xt-add-point"));
  if (watchedDocs.has(doc)) return;
  watchedDocs.add(doc);
  const view = doc.defaultView;
  const option = (alt) => {
    doc.documentElement.classList.toggle("xt-option", alt);
    const card = doc.elementFromPoint(lastPointer.x, lastPointer.y)?.closest(".xt-card");
    if (card) optionCheck.get(card)?.(lastPointer.x, lastPointer.y, alt);
  };
  view.addEventListener("pointermove", (e) => {
    lastPointer.x = e.clientX;
    lastPointer.y = e.clientY;
    doc.documentElement.classList.toggle("xt-option", e.altKey);
  }, { capture: true });
  view.addEventListener("keydown", (e) => e.key === "Alt" && option(true), { capture: true });
  view.addEventListener("keyup", (e) => e.key === "Alt" && option(false), { capture: true });
  view.addEventListener("blur", () => option(false));
}

/**
 * Where and when the last Option-press on a card was (GRC-12), by card,
 * kept outside the card's element: an Option-press in edit mode selects
 * (EDM-13) and draws the card again, so the browser's own double-click,
 * which needs both clicks on one element, never comes.
 */
const lastOptionPress = new Map();

/**
 * Option-double-click on a graphic's line while its editMode is polygon
 * (GRC-12): the engine adds a point there. Only on a card showing such a
 * graphic; the second press goes no further, whether or not a line was
 * near.
 */
function addPointsOnLines(cardEl, cardRef, parts, events) {
  if (!withPoints(parts).length && !withPaths(parts).length) return;
  optionCursors(cardEl, parts);
  cardEl.addEventListener(
    "pointerdown",
    (e) => {
      // A press anywhere but on a point deselects the point (GRC-13).
      if (!e.target.closest?.(".xt-point")) {
        selectedPoint = null;
        for (const h of cardEl.querySelectorAll(".xt-point-selected")) h.classList.remove("xt-point-selected");
      }
      if (e.button !== 0 || !e.altKey || e.target.closest?.(".xt-handle, .xt-point")) {
        lastOptionPress.delete(cardRef);
        return;
      }
      const [x, y] = cardPoint(cardEl, e);
      const last = lastOptionPress.get(cardRef);
      const double = last && e.timeStamp - last.time < 500 && Math.hypot(x - last.x, y - last.y) < 5;
      if (!double) {
        lastOptionPress.set(cardRef, { time: e.timeStamp, x, y });
        return;
      }
      lastOptionPress.delete(cardRef);
      e.stopImmediatePropagation();
      e.preventDefault();
      // Its release's click goes no further either. When the card is drawn
      // again before the release, the browser sends no click at all: the
      // catch then ends with the release, so it can't take a later click.
      const doc = cardEl.ownerDocument;
      const stopClick = (c) => c.stopPropagation();
      doc.addEventListener("click", stopClick, { capture: true, once: true });
      const release = () => setTimeout(() => doc.removeEventListener("click", stopClick, { capture: true }), 0);
      doc.addEventListener("pointerup", release, { capture: true, once: true });
      events.edit("addPoint", cardRef, { x, y });
    },
    { capture: true },
  );
}

/** The graphics with handles on their points (EDM-12), in groups too. */
function withPoints(parts) {
  return parts.flatMap((d) => [...(d.editPoints ? [d] : []), ...withPoints(d.children ?? [])]);
}

/**
 * A handle at each point of a graphic whose editMode is polygon (EDM-12),
 * whatever the tool. While one is dragged the shape follows it here; on
 * release the engine sets the point.
 */
function pointHandles(cardEl, cardRef, parts, sx, sy, editing, events) {
  const doc = cardEl.ownerDocument;
  for (const d of withPoints(parts)) {
    d.editPoints.points.forEach(([x, y], i) => {
      const handle = doc.createElement("div");
      handle.className = "xt-point";
      handle.dataset.for = d.ref;
      handle.dataset.index = String(i + 1);
      Object.assign(handle.style, { left: `${x - sx}px`, top: `${y - sy}px` });
      handle.setAttribute("aria-hidden", "true");
      handle.addEventListener("click", (e) => e.stopPropagation());
      curveOnDoubleClick(handle, cardRef, d.ref, i + 1, [x, y], events);
      if (isSelectedPoint(d.ref, [x, y])) handle.classList.add("xt-point-selected");
      handle.addEventListener("pointerdown", (start) => {
        if (start.button !== 0) return;
        start.preventDefault();
        start.stopPropagation();
        handle.setPointerCapture(start.pointerId);
        const z = zoomOf(handle);
        let to = [x, y];
        const onMove = (e) => {
          to = [Math.round(x + (e.clientX - start.clientX) / z), Math.round(y + (e.clientY - start.clientY) / z)];
          Object.assign(handle.style, { left: `${to[0] - sx}px`, top: `${to[1] - sy}px` });
          redrawShape(cardEl, d, i, to, editing, events);
        };
        const onUp = (e) => {
          handle.removeEventListener("pointermove", onMove);
          handle.removeEventListener("pointerup", onUp);
          handle.removeEventListener("pointercancel", onUp);
          if (e.type === "pointerup" && (to[0] !== x || to[1] !== y)) {
            if (isSelectedPoint(d.ref, [x, y])) selectedPoint = { control: d.ref, at: to };
            events.edit("point", cardRef, { control: d.ref, index: i + 1, x: to[0], y: to[1] });
          } else if (e.type === "pointerup") {
            clickedPoint(handle, d.ref, [x, y]);
          }
        };
        handle.addEventListener("pointermove", onMove);
        handle.addEventListener("pointerup", onUp);
        handle.addEventListener("pointercancel", onUp);
      });
      cardEl.append(handle);
    });
  }
}

/**
 * A gradient's from, to, and via points as numbers of the card, with the
 * defaults the engine would give (GRD-2).
 */
export function gradientPoints(g, box) {
  const point = (text, fallback) => {
    const [x, y] = String(text ?? "").split(",").map(Number);
    return Number.isFinite(x) && Number.isFinite(y) ? [x, y] : fallback;
  };
  const cx = box.left + box.width / 2;
  const cy = box.top + box.height / 2;
  return {
    from: point(g.from, [cx, cy]),
    to: point(g.to, [box.left + box.width * 0.875, cy]),
    via: point(g.via, [cx, box.top + box.height * 0.875]),
  };
}

/**
 * Handles at a gradient's from, to, and via points while its graphic's
 * editMode names it (GRD-7), whatever the tool, as OXT shows them: lines
 * from `from` to the other two. While one is dragged the gradient follows
 * it here; on release the engine sets the point, which undo takes back.
 */
function gradientHandles(cardEl, cardRef, parts, sx, sy, editing, events) {
  const doc = cardEl.ownerDocument;
  const NS = "http://www.w3.org/2000/svg";
  const all = (list) => list.flatMap((d) => [...(d.gradientEdit ? [d] : []), ...all(d.children ?? [])]);
  for (const d of all(parts)) {
    const which = d.gradientEdit;
    const points = gradientPoints(d.gradients[which], d.gradients.box);
    const bars = doc.createElementNS(NS, "svg");
    bars.setAttribute("class", "xt-handlebars xt-gradient-bars");
    bars.setAttribute("aria-hidden", "true");
    const line = (to) => {
      const l = doc.createElementNS(NS, "line");
      l.dataset.to = to;
      bars.append(l);
      return l;
    };
    const lines = { to: line("to"), via: line("via") };
    const place = () => {
      for (const [key, l] of Object.entries(lines)) {
        l.setAttribute("x1", String(points.from[0] - sx));
        l.setAttribute("y1", String(points.from[1] - sy));
        l.setAttribute("x2", String(points[key][0] - sx));
        l.setAttribute("y2", String(points[key][1] - sy));
      }
    };
    place();
    cardEl.append(bars);
    for (const key of ["from", "to", "via"]) {
      const [x, y] = points[key];
      const handle = doc.createElement("div");
      handle.className = `xt-point xt-gradient-point xt-gradient-${key}`;
      handle.dataset.for = d.ref;
      handle.dataset.key = key;
      handle.title = key;
      Object.assign(handle.style, { left: `${x - sx}px`, top: `${y - sy}px` });
      handle.setAttribute("aria-hidden", "true");
      handle.addEventListener("click", (e) => e.stopPropagation());
      handle.addEventListener("pointerdown", (start) => {
        if (start.button !== 0) return;
        start.preventDefault();
        start.stopPropagation();
        handle.setPointerCapture(start.pointerId);
        const z = zoomOf(handle);
        let to = [x, y];
        const onMove = (e) => {
          to = [Math.round(x + (e.clientX - start.clientX) / z), Math.round(y + (e.clientY - start.clientY) / z)];
          Object.assign(handle.style, { left: `${to[0] - sx}px`, top: `${to[1] - sy}px` });
          points[key] = to;
          place();
          // The graphic drawn again with the gradient's point moved.
          const el = cardEl.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`);
          if (!el) return;
          const gradient = { ...d.gradients[which], [key]: `${to[0]},${to[1]}` };
          const shown = build(doc, { ...d, gradients: { ...d.gradients, [which]: gradient } }, events);
          if (editing && !d.browse) shown.inert = true;
          el.replaceWith(shown);
        };
        const onUp = (e) => {
          handle.removeEventListener("pointermove", onMove);
          handle.removeEventListener("pointerup", onUp);
          handle.removeEventListener("pointercancel", onUp);
          if (e.type === "pointerup" && (to[0] !== x || to[1] !== y)) {
            events.edit("gradient", cardRef, { control: d.ref, key, x: to[0], y: to[1] });
          }
        };
        handle.addEventListener("pointermove", onMove);
        handle.addEventListener("pointerup", onUp);
        handle.addEventListener("pointercancel", onUp);
      });
      cardEl.append(handle);
    }
  }
}

/** Draw a graphic again with its point `index` (from 0) at `to`. */
function redrawShape(cardEl, d, index, to, editing, events) {
  const el = cardEl.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`);
  if (!el) return;
  let n = 0;
  const pieces = d.shape.pieces.map((piece) =>
    piece.map((p) => (n++ === index ? [to[0] - d.editPoints.left, to[1] - d.editPoints.top] : p)),
  );
  const shown = build(cardEl.ownerDocument, { ...d, shape: { ...d.shape, pieces } }, events);
  if (editing && !d.browse) shown.inert = true;
  el.replaceWith(shown);
}

/** A selected control's handles, named for the sides they move. */
const HANDLES = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];

/**
 * Editing a card with the mouse (EDM-4 to EDM-6). The engine decides what a
 * press selects and where a drag puts things; here they only follow the
 * pointer. A drag that starts where nothing is draws a box, and what it
 * touches is selected on release.
 */
function editWithMouse(cardEl, ref, events) {
  // Control-click asks for a menu on a Mac, as the right button does.
  const asksForMenu = (e) => e.ctrlKey && /Mac/.test(globalThis.navigator?.platform ?? "");
  const doc = cardEl.ownerDocument;
  cardEl.classList.add("xt-editing");
  // Option-click (Alt-click) selects a control that can't be selected
  // (EDM-13), which otherwise acts as in Browse: caught on the way down,
  // so the control gets neither the press nor the click.
  cardEl.addEventListener(
    "pointerdown",
    (e) => {
      const part = e.target.closest?.("[data-ref]");
      if (e.button !== 0 || !e.altKey || e.target === cardEl || !part || part === cardEl || !cardEl.contains(part)) return;
      if (e.target.closest(".xt-handle, .xt-point")) return;
      e.stopPropagation();
      e.preventDefault();
      const stopClick = (c) => c.stopPropagation();
      cardEl.addEventListener("click", stopClick, { capture: true, once: true });
      setTimeout(() => cardEl.removeEventListener("click", stopClick, { capture: true }), 1000);
      press(e, true);
    },
    { capture: true },
  );
  cardEl.addEventListener("pointerdown", (e) => {
    const handle = e.target.closest?.(".xt-handle");
    if (e.button !== 0 || asksForMenu(e) || (e.target !== cardEl && !handle)) return;
    press(e, false);
  });
  // The objects' menu (IDE-12): what is under the mouse is selected first,
  // unless it is already, with others; the library opens the menu.
  cardEl.addEventListener("contextmenu", async (e) => {
    if (e.target !== cardEl && !e.target.closest?.(".xt-handle")) return;
    const [x, y] = cardPoint(cardEl, e);
    await events.edit("press", ref, { x, y, extend: false, any: false });
    events.send(ref, "xtObjectMenu");
  });
  function press(e, any) {
    // The release comes to the window pressed in: a stack's own system
    // window, not always this page's (STA-11).
    const pressedIn = e.view ?? globalThis;
    const handle = e.target.closest?.(".xt-handle");
    const [x, y] = cardPoint(cardEl, e);
    const extend = e.shiftKey;
    // What a drag does: known at once for a handle, else after the press.
    let drag = handle ? { op: "resize", control: handle.parentElement.dataset.for, handle: handle.dataset.side } : null;
    // With Option (Alt), an image isn't scaled: it is cropped, or gets clear
    // pixels at its sides to paint on (EDM-14).
    if (drag && e.altKey && /^image\b/.test(drag.control)) drag.crop = true;
    let last = e;
    let down = true;
    let dragging = false;
    let box = null;
    const before = new Map();
    const z = zoomOf(cardEl);
    const data = () => ({ ...drag, dx: Math.round((last.clientX - e.clientX) / z), dy: Math.round((last.clientY - e.clientY) / z), extend: last.shiftKey });
    const draw = () => {
      // A click that slips a little is still a click.
      dragging ||= Math.hypot(last.clientX - e.clientX, last.clientY - e.clientY) >= 4;
      if (!drag || !dragging) return;
      if (drag.op !== "box") return showPlaces(doc, ref, events.editPreview(drag.op, ref, data()), before, events, drag.crop);
      // The press redraws the card, so the box is on the page, not on it.
      box ??= doc.body.appendChild(Object.assign(doc.createElement("div"), { className: "xt-edit-box" }));
      Object.assign(box.style, {
        left: `${Math.min(e.clientX, last.clientX)}px`,
        top: `${Math.min(e.clientY, last.clientY)}px`,
        width: `${Math.abs(last.clientX - e.clientX)}px`,
        height: `${Math.abs(last.clientY - e.clientY)}px`,
      });
    };
    const pressed = handle
      ? null
      : events.edit("press", ref, { x, y, extend, any }).then((hit) => {
          if (hit !== null) drag = { op: hit ? "move" : "box" };
          if (down) draw();
        });
    const move = (m) => {
      last = m;
      draw();
    };
    const end = async (up) => {
      last = up;
      down = false;
      pressedIn.removeEventListener("pointermove", move);
      pressedIn.removeEventListener("pointerup", end);
      pressedIn.removeEventListener("pointercancel", end);
      box?.remove();
      await pressed;
      dragging ||= Math.hypot(up.clientX - e.clientX, up.clientY - e.clientY) >= 4;
      if (drag && dragging && up.type === "pointerup") {
        const { dx, dy } = data();
        const [x2, y2] = [x + dx, y + dy];
        const rect = { left: Math.min(x, x2), top: Math.min(y, y2), right: Math.max(x, x2), bottom: Math.max(y, y2) };
        await events.edit(drag.op, ref, drag.op === "box" ? { ...rect, extend } : data());
      }
      // Nothing is drawn again if all is where it was: the controls go back
      // as they were, and one drawn at another size is put back.
      for (const [el, saved] of before) {
        if (saved.shown) saved.shown.isConnected && saved.shown.replaceWith(el);
        else Object.assign(el.style, saved);
      }
    };
    pressedIn.addEventListener("pointermove", move);
    pressedIn.addEventListener("pointerup", end);
    pressedIn.addEventListener("pointercancel", end);
  }
}

/**
 * A press with a drawing or paint tool ends typing in a field, such as the
 * Message Box, so that Delete acts on what is then selected (TL-9, PNT-21).
 * The browser doesn't end it by itself, as the press is taken.
 */
function stopTyping(doc) {
  const field = doc.activeElement;
  if (field?.matches?.("textarea, input, [contenteditable]")) field.blur();
}

/**
 * The polygon being drawn, if any (TL-11). A card is drawn anew when another
 * tool is chosen, wherever that was (the Tools palette may be a system
 * window of its own), and `buildCard` then ends the polygon.
 */
let openShape = null;

/** Command- or Option-click, which ends a shape and goes back to Edit (TL-11). */
const endsShape = (e) => e.altKey || (/Mac/.test(globalThis.navigator?.platform ?? "") ? e.metaKey : e.ctrlKey);

/**
 * A polygon drawn from click to click, with a paint tool (PNT-20) or the
 * graphic tool (TL-10). `points` holds its corners so far, then where the
 * mouse is. A double-click or Return ends it, the first corner closes it,
 * and Escape drops it: `done(kept, closed)`. `show` is called when it
 * changes. A side may be dragged too. Gives what each press after the first
 * does, what a move does, and how to stop. Choosing another tool ends it
 * too, kept as far as it got (TL-11).
 */
function cornerByCorner(cardEl, pressedIn, points, { show, done }) {
  let corners = 1;
  const near = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]) <= 3;
  const stop = () => {
    pressedIn.removeEventListener("keydown", keys, true);
    pressedIn.removeEventListener("pointerup", side);
    if (openShape === open) openShape = null;
  };
  const finish = (closed) => {
    points.length = corners;
    stop();
    // One corner is no polygon.
    return done(corners > 1, closed);
  };
  const press = (at) => {
    const p = cardPoint(cardEl, at);
    points.length = corners;
    // The same place again is a double click; the first corner closes it.
    if (near(p, points[corners - 1])) return finish(false);
    if (corners > 2 && near(p, points[0])) return finish(true);
    points.push(p);
    corners++;
    show();
  };
  // A side dragged: the release is its other corner.
  const side = (up) => {
    // Not one let go in another window, such as on a tool.
    if (!cardEl.contains(up.target)) return;
    if (!near(cardPoint(cardEl, up), points[corners - 1])) press(up);
  };
  const keys = (k) => {
    if (!["Enter", "Escape"].includes(k.key)) return;
    k.preventDefault();
    k.stopPropagation();
    if (k.key === "Enter") return finish(false);
    stop();
    done(false, false);
  };
  pressedIn.addEventListener("pointerup", side);
  pressedIn.addEventListener("keydown", keys, true);
  const open = { ref: cardEl.dataset.ref, cardEl, finish: () => finish(false) };
  openShape = open;
  return {
    press,
    finish: open.finish,
    stop,
    move: (p) => {
      points.length = corners;
      points.push(p);
    },
  };
}

/**
 * OXTide's PenTool icon (the maintainer's outline pen, web/icons), as the
 * cursor while the pen tool draws a path (PEN-2, maintainer 2026-12-22):
 * black with a white edge, so it shows on any card; its nib's tip is the
 * hot spot.
 */
const PEN_PATH =
  "M785.237 844.885c-32.299 32.171-88.619 32.043-120.661-0.213l-76.117-76.416-94.123-94.123h-195.669c-0.009 0-0.019 0-0.030 0-18.312 0-33.925-11.56-39.938-27.78l-0.096-0.295-170.667-469.333c-5.675-15.573-1.792-33.024 9.899-44.757l85.333-85.333c7.702-7.721 18.352-12.497 30.117-12.497 5.255 0 10.287 0.953 14.933 2.695l-0.293-0.096 469.333 170.667c16.515 6.109 28.075 21.722 28.075 40.034 0 0.011 0 0.021 0 0.032v-0.002 195.669l94.208 94.208 76.459 76.672c16.128 16.128 25.003 37.589 24.96 60.373 0 22.827-8.917 44.288-25.088 60.373l-110.635 110.123zM652.501 490.965c-7.723-7.696-12.501-18.342-12.501-30.104 0-0.022 0-0.043 0-0.065v0.003-183.467l-394.624-143.488 199.296 199.296c1.109-0.043 2.219-0.341 3.328-0.341 35.346 0 64 28.654 64 64s-28.654 64-64 64c-35.346 0-64-28.654-64-64v0c0-1.109 0.299-2.219 0.341-3.328l-199.296-199.296 143.488 394.624h183.467c11.349 0 22.187 4.48 30.165 12.501l76.501 76.501 110.336-110.336-76.501-76.501zM789.291 627.84l-110.336 110.336 46.037 46.251 110.635-110.123-46.336-46.464z";
export const PEN_CURSOR = `url("data:image/svg+xml,${encodeURIComponent(
  `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="-40 -40 1104 1104"><path d="${PEN_PATH}" fill="#000" stroke="#fff" stroke-width="56" paint-order="stroke"/></svg>`,
)}") 2 2, crosshair`;

/**
 * The SVG path of the points the pen tool has put down (PEN-1): a point
 * with handles is smooth, and a segment that leaves or reaches one is a
 * cubic curve, any other a line. `hover` is where the mouse is, joined to
 * the last point while the path is open; `closed` joins the last point to
 * the first and ends with Z.
 */
export function penPath(points, closed = false, hover = null) {
  const at = (p) => `${Math.round(p[0] * 10) / 10},${Math.round(p[1] * 10) / 10}`;
  const all = hover && !closed ? [...points, { p: hover }] : points;
  if (!all.length) return "";
  const segment = (a, b) => (a.out || b.in ? `C${at(a.out ?? a.p)} ${at(b.in ?? b.p)} ${at(b.p)}` : `L${at(b.p)}`);
  let d = `M${at(all[0].p)}`;
  for (let i = 1; i < all.length; i++) d += ` ${segment(all[i - 1], all[i])}`;
  if (closed && all.length > 2) d += ` ${segment(all.at(-1), all[0])} Z`;
  return d;
}

/**
 * Drawing a new control with an object tool (TL-3), as in MetaCard and
 * OpenXTalk: press anywhere on the card, drag out its rect, and let go; a
 * click makes one of the kind's own size. The engine makes it; here a box
 * only follows the pointer.
 */
function createWithMouse(cardEl, ref, events, style = "") {
  const doc = cardEl.ownerDocument;
  // The polygon being drawn (TL-10): what a press does while there is one.
  let corner = null;
  // The path the pen tool is drawing (PEN-1), and its cursor (PEN-2).
  let pen = null;
  cardEl.classList.add("xt-creating");
  if (style === "path") {
    cardEl.classList.add("xt-pen");
    cardEl.style.setProperty("--xt-pen", PEN_CURSOR);
  }
  cardEl.addEventListener(
    "pointerdown",
    (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      stopTyping(doc);
      if (style && endsShape(e)) {
        // Both wait their turn, so the shape is made before the tool goes.
        corner?.finish();
        pen?.finish(false);
        events.edit("pointer", ref, {});
        return;
      }
      if (corner) return corner.press(e);
      if (style === "path") {
        pen ??= penByPen(cardEl, ref, e.view ?? globalThis, events, () => (pen = null));
        return pen.press(e);
      }
      // The release comes to the window pressed in: a stack's own system
      // window, not always this page's (STA-11).
      const pressedIn = e.view ?? globalThis;
      const [x1, y1] = cardPoint(cardEl, e);
      // Every corner of a polygon, or where the mouse went for a curve.
      const points = style ? [[x1, y1]] : [];
      const z = zoomOf(cardEl);
      let last = e;
      // What shows while the mouse is down (TL-8): the control as it would
      // be made, drawn at most once a display frame, and each one taking
      // the place of the last at once, so that nothing flickers. A kind the
      // engine can't show yet has a plain box.
      let shown = null;
      let waiting = false;
      let ended = false;
      const replace = (el) => {
        if (shown?.isConnected) shown.replaceWith(el);
        else (el.classList.contains("xt-edit-box") ? doc.body : cardEl).append(el);
        shown = el;
      };
      // A press that slips a little is still a click.
      const still = () => points.length < 2 && Math.hypot(last.clientX - e.clientX, last.clientY - e.clientY) < 4;
      const place = () => {
        const far = (a, b) => Math.round((a - b) / z);
        const [x2, y2] = still() ? [x1, y1] : [x1 + far(last.clientX, e.clientX), y1 + far(last.clientY, e.clientY)];
        if (points.length < 2) return { x1, y1, x2, y2 };
        const [px, py] = points.at(-1);
        return { x1, y1, x2: px, y2: py, style, points: points.map((p) => p.join(",")).join(" ") };
      };
      const draw = () => {
        waiting = false;
        if (ended || !cardEl.isConnected || (still() && !shown)) return;
        const part = events.createPreview?.(ref, place());
        if (part) {
          const el = build(doc, describePart(part, 0, 0), {});
          // It isn't a part yet, so it isn't found as one.
          delete el.dataset.ref;
          el.classList.add("xt-new-part");
          el.inert = true;
          replace(el);
          return;
        }
        const box = Object.assign(doc.createElement("div"), { className: "xt-edit-box" });
        Object.assign(box.style, {
          left: `${Math.min(e.clientX, last.clientX)}px`,
          top: `${Math.min(e.clientY, last.clientY)}px`,
          width: `${Math.abs(last.clientX - e.clientX)}px`,
          height: `${Math.abs(last.clientY - e.clientY)}px`,
        });
        replace(box);
      };
      const later = () => {
        if (waiting) return;
        waiting = true;
        requestAnimationFrame(draw);
      };
      const move = (m) => {
        // Drawn anew: `buildCard` ends this one.
        if (corner && !cardEl.isConnected) return;
        last = m;
        if (corner) corner.move(cardPoint(cardEl, m));
        else if (style === "curve" && (points.length > 1 || !still())) points.push(cardPoint(cardEl, m));
        later();
      };
      const end = async (up) => {
        ended = true;
        corner?.stop();
        corner = null;
        pressedIn.removeEventListener("pointermove", move);
        pressedIn.removeEventListener("pointerup", end);
        pressedIn.removeEventListener("pointercancel", end);
        // It stays until the new control itself is drawn.
        try {
          if (up.type === "pointerup") await events.edit("create", ref, place());
        } finally {
          shown?.remove();
        }
      };
      pressedIn.addEventListener("pointermove", move);
      // A press on a control selects it, so no polygon begins there.
      if (style === "polygon" && events.createPreview?.(ref, place())) {
        corner = cornerByCorner(cardEl, pressedIn, points, {
          show: later,
          done: (kept) => end({ type: kept ? "pointerup" : "none" }),
        });
        return;
      }
      pressedIn.addEventListener("pointerup", end);
      pressedIn.addEventListener("pointercancel", end);
    },
    { capture: true },
  );
}

/**
 * The pen tool (PEN-1, maintainer 2026-12-22): a path put down point by
 * point. A click puts a corner; a press dragged puts a smooth point, its
 * handles following the mouse (the one behind mirrors the one ahead). A
 * click on the first point closes the path; a double-click, a click on the
 * last point, or Return ends it open; Escape drops it. Command- or
 * Option-click ends it and goes back to Edit, and choosing another tool
 * keeps it as far as it got (TL-11). While it is drawn, the graphic it
 * will make follows the mouse, joined to the last point. The engine makes
 * it from the path, in the card's coordinates.
 */
function penByPen(cardEl, ref, pressedIn, events, gone) {
  const doc = cardEl.ownerDocument;
  const points = [];
  let held = null;
  let hover = null;
  let shown = null;
  let waiting = false;
  let over = false;
  const near = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]) <= 3;
  const place = (closed = false, withHover = true) => {
    const svgpath = penPath(points, closed, withHover ? hover : null);
    const xs = points.map((q) => q.p[0]);
    const ys = points.map((q) => q.p[1]);
    return { x1: Math.min(...xs), y1: Math.min(...ys), x2: Math.max(...xs), y2: Math.max(...ys), style: "path", svgpath };
  };
  const draw = () => {
    waiting = false;
    if (over || !cardEl.isConnected || !points.length) return;
    const part = events.createPreview?.(ref, place());
    if (!part) return;
    const el = build(doc, describePart(part, 0, 0), {});
    delete el.dataset.ref;
    el.classList.add("xt-new-part");
    el.inert = true;
    if (shown?.isConnected) shown.replaceWith(el);
    else cardEl.append(el);
    shown = el;
  };
  const later = () => {
    if (waiting) return;
    waiting = true;
    requestAnimationFrame(draw);
  };
  const stop = () => {
    over = true;
    pressedIn.removeEventListener("pointermove", move);
    pressedIn.removeEventListener("pointerup", up);
    pressedIn.removeEventListener("keydown", keys, true);
    if (openShape === open) openShape = null;
    gone();
  };
  const finish = async (closed) => {
    if (over) return;
    stop();
    try {
      if (points.length > 1) await events.edit("create", ref, place(closed, false));
    } finally {
      shown?.remove();
    }
  };
  const move = (m) => {
    if (!cardEl.isConnected) return;
    const p = cardPoint(cardEl, m);
    if (held && !near(p, held.p)) {
      held.out = p;
      held.in = [2 * held.p[0] - p[0], 2 * held.p[1] - p[1]];
      hover = null;
    } else if (!held) hover = p;
    later();
  };
  const up = () => {
    held = null;
  };
  const keys = (k) => {
    if (!["Enter", "Escape"].includes(k.key)) return;
    k.preventDefault();
    k.stopPropagation();
    if (k.key === "Enter") return finish(false);
    stop();
    shown?.remove();
  };
  pressedIn.addEventListener("pointermove", move);
  pressedIn.addEventListener("pointerup", up);
  pressedIn.addEventListener("keydown", keys, true);
  const open = { ref: cardEl.dataset.ref, cardEl, finish: () => finish(false) };
  openShape = open;
  return {
    finish,
    press: (e) => {
      const p = cardPoint(cardEl, e);
      if (points.length && near(p, points.at(-1).p)) return finish(false);
      if (points.length > 2 && near(p, points[0].p)) return finish(true);
      held = { p };
      points.push(held);
      hover = null;
      later();
    },
  };
}

/**
 * With a paint tool (PNT-8), a press, the mouse's path, and its release
 * paint a stroke. While the mouse is down the picture changes as it will
 * (PNT-15): the engine paints the stroke so far without keeping it, and
 * the page draws the pixels that changed on a canvas in the image's place,
 * at most once a display frame, however fast the mouse moves. A shape
 * follows the mouse, and each frame starts from the picture at the press.
 * The release sends the whole stroke, kept as one step to undo. Without a
 * preview (a program with no picture codec), a thin line shows the path.
 */
function paintWithMouse(cardEl, ref, tool, events) {
  cardEl.classList.add("xt-painting");
  const doc = cardEl.ownerDocument;
  const freehand = /^(pencil|brush|eraser|spray|curve|polygon|lasso) tool$/.test(tool);
  // The polygon being drawn (PNT-20): what a press does while there is one.
  let corner = null;
  cardEl.classList.add("xt-creating");
  cardEl.addEventListener(
    "pointerdown",
    (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      stopTyping(doc);
      if (corner) return corner.press(e);
      // The release comes to the window pressed in: a stack's own system
      // window, not always this page's (STA-11).
      const pressedIn = e.view ?? globalThis;
      const points = [cardPoint(cardEl, e)];
      const ns = "http://www.w3.org/2000/svg";
      const svg = doc.createElementNS(ns, "svg");
      svg.setAttribute("class", "xt-paint-preview");
      const mark = doc.createElementNS(ns, "polyline");
      svg.append(mark);
      cardEl.append(svg);
      const show = () => {
        const [a, b] = [points[0], points.at(-1)];
        // The select tool's box (PNT-21) is from point to point.
        const box = [a, [b[0], a[1]], b, [a[0], b[1]], a];
        const shown = freehand ? points : tool === "select tool" ? box : [a, b];
        mark.setAttribute("points", shown.map(([x, y]) => `${x + 0.5},${y + 0.5}`).join(" "));
      };
      const path = () => points.map((p) => p.join(",")).join(" ");
      // The live picture: a canvas over the image (hidden meanwhile), or
      // where the new image the stroke makes will be.
      let canvas = null;
      let image = null;
      const chosen = cardEl.querySelector(".xt-paint-selection");
      let waiting = false;
      let ended = false;
      const paintFrame = () => {
        waiting = false;
        if (ended) return;
        const frame = events.paintPreview?.(ref, path());
        if (!frame) return;
        if (!canvas) {
          canvas = doc.createElement("canvas");
          canvas.className = "xt-paint-live";
          canvas.width = frame.width;
          canvas.height = frame.height;
          image = frame.image ? cardEl.querySelector(`[data-ref="${CSS.escape(frame.image)}"]`) : null;
          if (image) {
            // In the image's own place, so what is drawn over it still is.
            const { left, top, width, height } = image.style;
            Object.assign(canvas.style, { left, top, width, height });
            image.after(canvas);
            image.style.visibility = "hidden";
          } else {
            const [left, top, width, height] = frame.rect;
            Object.assign(canvas.style, { left: `${left}px`, top: `${top}px`, width: `${width}px`, height: `${height}px` });
            cardEl.append(canvas);
          }
          svg.style.display = "none";
          if (chosen) chosen.style.visibility = "hidden";
        }
        const [x, y, w, h] = frame.changed;
        if (w > 0 && h > 0) canvas.getContext("2d").putImageData(new ImageData(frame.rgba, w, h), x, y);
      };
      const later = () => {
        if (waiting) return;
        waiting = true;
        requestAnimationFrame(paintFrame);
      };
      show();
      paintFrame();
      const move = (m) => {
        // Drawn anew, as when another tool is chosen: this one is over.
        if (!cardEl.isConnected) return corner ? undefined : end({ type: "gone" });
        const p = cardPoint(cardEl, m);
        const last = points.at(-1);
        if (corner) corner.move(p);
        else if (p[0] !== last[0] || p[1] !== last[1]) points.push(p);
        show();
        later();
      };
      const clear = () => {
        svg.remove();
        canvas?.remove();
        if (image) image.style.visibility = "";
        if (chosen) chosen.style.visibility = "";
      };
      const end = async (up) => {
        ended = true;
        corner?.stop();
        corner = null;
        pressedIn.removeEventListener("pointermove", move);
        pressedIn.removeEventListener("pointerup", end);
        pressedIn.removeEventListener("pointercancel", end);
        if (up.type !== "pointerup") {
          clear();
          return;
        }
        // The live picture stays until the kept one is drawn.
        try {
          await events.edit("paint", ref, { points: path(), tool });
        } finally {
          clear();
        }
      };
      pressedIn.addEventListener("pointermove", move);
      if (tool === "polygon tool") {
        corner = cornerByCorner(cardEl, pressedIn, points, {
          show: () => {
            show();
            later();
          },
          done: (kept, closed) => {
            if (closed) points.push(points[0]);
            end({ type: kept ? "pointerup" : "none" });
          },
        });
        return;
      }
      pressedIn.addEventListener("pointerup", end);
      pressedIn.addEventListener("pointercancel", end);
    },
    { capture: true },
  );
}

/** What each part's element was described from (EDM-6). */
const sources = new WeakMap();
/** A control drawn at another size while it is resized: the element it
 *  stands in for. */
const standsFor = new WeakMap();

/**
 * Show controls and their outlines where the engine would put them. `before`
 * keeps their styles, to put back. A control whose size changes is drawn
 * again at that size (EDM-6), as it will be on release: text wraps, shapes
 * and their points stretch, a group shows its controls. One that only
 * moves is shifted, which is quicker. With `outline`, only the outline
 * follows the mouse: an image being cropped keeps its pixels where they are
 * (EDM-14).
 */
function showPlaces(doc, card, places, before, events, outline = false) {
  // Found again each time: a script may have drawn the card anew.
  const cardEl = doc.querySelector(`.xt-card[data-ref="${CSS.escape(card)}"]`);
  for (const [ref, from, to] of cardEl ? places : []) {
    const [a, b] = [parseRect(from), parseRect(to)];
    const name = CSS.escape(ref);
    const resized = a.width !== b.width || a.height !== b.height;
    for (const el of cardEl.querySelectorAll(`[data-ref="${name}"], .xt-selected[data-for="${name}"]`)) {
      if (outline && !el.matches(".xt-selected")) continue;
      const original = standsFor.get(el) ?? el;
      // A player or browser lives in a layer of its own: it is stretched.
      if (sources.has(original) && (resized || original !== el) && !el.classList.contains("xt-embed-slot")) {
        drawAtSize(doc, el, original, a, b, before, events);
        continue;
      }
      if (!before.has(el)) {
        const { translate, width, height } = el.style;
        before.set(el, { translate, width, height });
      }
      const old = before.get(el);
      el.style.translate = `${b.left - a.left}px ${b.top - a.top}px`;
      el.style.width = `${parseFloat(old.width) + b.width - a.width}px`;
      el.style.height = `${parseFloat(old.height) + b.height - a.height}px`;
    }
  }
}

/**
 * Draw a control again with the rect `to`, as the engine would draw it
 * (EDM-6): from what it was described from, its points stretched from
 * `from` to `to` as the engine stretches them (GRC-2). It takes the place
 * of what is shown; `before` keeps the control as it was, to put back.
 */
function drawAtSize(doc, el, original, from, to, before, events) {
  const source = sources.get(original);
  const { part, originLeft, originTop } = source;
  const props = { ...part.props, rect: `${to.left},${to.top},${to.left + to.width},${to.top + to.height}` };
  if (props.points) props.points = stretchPoints(props.points, from, to);
  // Its handles stay as they were until the engine sets the rect.
  const again = describePart({ ...part, props, pathHandles: "" }, originLeft, originTop);
  const shown = build(doc, again, events);
  shown.inert = original.inert;
  sources.set(shown, source);
  standsFor.set(shown, original);
  el.replaceWith(shown);
  before.set(original, { shown });
}

/** Points moved and stretched from one rect to another, rounded, as the
 *  engine maps them when a graphic's rect changes (GRC-2). */
export function stretchPoints(text, from, to) {
  const scale = (a0, size0, b0, size1, v) => (size0 === 0 ? v - a0 + b0 : b0 + ((v - a0) * size1) / size0);
  return String(text)
    .split("\n")
    .map((line) => {
      const m = /^\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*$/.exec(line);
      if (!m) return line;
      const x = Math.round(scale(from.left, from.width, to.left, to.width, Number(m[1])));
      const y = Math.round(scale(from.top, from.height, to.top, to.height, Number(m[2])));
      return `${x},${y}`;
    })
    .join("\n");
}

/** The outlines of selected objects (SEL-8), in groups too. They are drawn
 *  over the card, never part of the objects. */
export function selectedBoxes(parts) {
  return parts
    .filter((p) => p.visible)
    .flatMap((p) => [...(p.selected ? [p.selected] : []), ...selectedBoxes(p.children ?? [])]);
}

// ----- the window manager (CLAUDE.md 5.23) ---------------------------------
//
// In a web page there is no window manager, so this backend is one. Each
// open stack is a window: a frame with a title bar around its current card.
// The screen is the element the windows are drawn in.

/** Title bar heights by mode; palettes have a slim one. */
const TITLE_HEIGHT = { palette: 20, default: 30 };
const TASKBAR_HEIGHT = 32;
const MENUBAR_HEIGHT = 24;
const BORDER = 1;

/**
 * The open stacks as window descriptions, in the order to draw them (back
 * to front): ordinary windows in their engine order, then palettes (always
 * above them), then a modal window last, above everything. `box` is the
 * frame's place on the screen; the stack's rect is its content area (the
 * card), as in LiveCode, so the frame sits around it.
 */
/** The strip a menu is torn off by, in pixels (MNU-29). */
const TEAR_HEIGHT = 10;

/** Is a stack in this mode shown as a menu (MNU-28)? */
export function isMenuMode(mode) {
  return mode === "pulldown" || mode === "popup" || mode === "option";
}

export function describeWindows(view) {
  const windows = (view?.windows ? Object.values(view.windows) : [])
    .filter((w) => w.visible === undefined || isTrue(w.visible))
    .map((w) => {
      const content = parseRect(w.rect);
      // WIN-54: a system window looks like a palette and is in front of
      // every other stack's.
      const system = String(w.decorations ?? "").toLowerCase().split(",").some((d) => d.trim() === "system");
      const given = String(w.mode ?? "toplevel").toLowerCase();
      const mode = system && !isMenuMode(given) && given !== "modal" ? "palette" : given;
      // WIN-55: a window with a shape of its own has no frame.
      const shape = w.shape ? { src: w.shape, size: String(w.shapeSize).split(",").map(Number) } : null;
      // WIN-50: a fullscreen stack has no frame, whatever its decorations.
      const full = isTrue(w.fullscreen);
      const decorations = parseDecorations(full || shape ? "" : w.decorations, mode);
      // A menu that can be torn off has a strip in place of a title
      // (MNU-29).
      const tearOff = isMenuMode(mode) && isTrue(w.tearOff);
      const title = decorations.title ? (TITLE_HEIGHT[mode] ?? TITLE_HEIGHT.default) : tearOff ? TEAR_HEIGHT : 0;
      const menubar = describeMenus(w.menubar);
      // The rect is the card area: the title bar and a menubar sit above it.
      const above = title + (menubar.length ? MENUBAR_HEIGHT : 0);
      const border = decorations.frame ? BORDER : 0;
      // The card's point at the window's top left (WIN-15).
      const [scrollX, scrollY] = String(w.scroll ?? "0,0").split(",").map(Number);
      // Drawn larger or smaller from the card's top left (WIN-32); the
      // rect stays in the stack's own units. Empty or nonsense is 1.
      const scale = Number(w.scaleFactor) > 0 ? Number(w.scaleFactor) : 1;
      // The card's own zooms its surface inside the window, which keeps
      // its size and scrolls (WIN-33).
      const own = Number(w.card?.props?.scalefactor ?? w.card?.props?.scaleFactor);
      const cardScale = own > 0 ? own : 1;
      return {
        ref: w.ref,
        mode,
        decorations,
        ...(full ? { fullscreen: String(w.fullscreenMode ?? "").toLowerCase() || "resize" } : {}),
        ...(system ? { system } : {}),
        ...(shape ? { shape } : {}),
        resizable: !full && !shape && isTrue(w.resizable) && mode !== "modal" && !isMenuMode(mode),
        ...(tearOff ? { tearOff } : {}),
        // How small and large the person may drag it (WIN-20).
        limits: {
          minWidth: Number(w.minWidth) || 0,
          minHeight: Number(w.minHeight) || 0,
          maxWidth: Number(w.maxWidth) || Infinity,
          maxHeight: Number(w.maxHeight) || Infinity,
        },
        iconic: isTrue(w.iconic),
        title: w.title ?? "",
        top: isTrue(w.top),
        ...(isTrue(w.editing) ? { editing: true } : {}),
        // WIN-57
        ...(mode === "palette" && view?.hidePalettes ? { hides: isTrue(view.hidePalettes) } : {}),
        ...(Number(w.blendLevel) ? { opacity: 1 - Number(w.blendLevel) / 100 } : {}),
        ...(w.creating ? { creating: w.creating } : {}),
        ...(w.creatingStyle ? { creatingStyle: w.creatingStyle } : {}),
        ...(w.painting ? { painting: w.painting } : {}),
        ...(w.paintSelection ? { paintSelection: w.paintSelection } : {}),
        ...(w.paintSelectionPath ? { paintSelectionPath: w.paintSelectionPath } : {}),
        content,
        scale,
        titleHeight: title,
        box: {
          left: content.left - border,
          top: content.top - above - border,
          width: content.width * scale + 2 * border,
          height: content.height * scale + above + 2 * border,
        },
        card: {
          ref: w.card?.ref ?? "",
          width: content.width,
          height: content.height,
          name: w.card?.props?.name ?? "",
          ...(w.editRect ? { editRect: w.editRect } : {}),
          // Drawn at both scales; a card with its own sits in a viewport
          // the size of the window's content (WIN-32, WIN-33).
          ...(scale * cardScale !== 1 ? { scale: scale * cardScale } : {}),
          ...(cardScale !== 1 ? { viewport: { width: content.width * scale, height: content.height * scale } } : {}),
          ...(w.scroll ? { scroll: w.scroll } : {}),
          ...cardColors(w.card, w.stack),
        },
        appearance: w.appearance === "dark" ? "dark" : "light",
        menubar,
        parts: (w.parts ? Object.values(w.parts) : []).map((p) => describePart(p, scrollX, scrollY)),
      };
    });
  const rank = (w) => (isMenuMode(w.mode) ? 3 : w.mode === "modal" ? 2 : w.system ? 1.5 : w.mode === "palette" ? 1 : 0);
  // A stable sort keeps the engine's back-to-front order within each rank.
  return windows.map((w, i) => [w, i]).sort((a, b) => rank(a[0]) - rank(b[0]) || a[1] - b[1]).map(([w]) => w);
}

/** A menubar's menu buttons from the view, as the page draws them. */
export function describeMenus(menubar) {
  return (menubar ? Object.values(menubar) : []).map((m) => ({
    ref: m.ref,
    label: m.props?.label || m.props?.name || "",
    enabled: m.props?.enabled === undefined || isTrue(m.props.enabled),
    items: menuItems(m.menu),
  }));
}

/**
 * The menus of the whole screen (MNU-16), `the defaultMenubar`, in `bar`:
 * as a desktop's menu bar, outside every window. Hidden when there are none.
 */
export function renderMenubar(bar, view, events) {
  const menus = describeMenus(view?.menubar);
  const drawn = JSON.stringify(menus);
  if (bar.dataset.drawn === drawn) return;
  bar.dataset.drawn = drawn;
  bar.hidden = menus.length === 0;
  bar.replaceChildren(...(menus.length ? [buildMenubar(bar.ownerDocument, { menubar: menus }, events)] : []));
}

/** Close the stacks shown as menus, the front one first (MNU-28). */
export function closeStackMenus(windows, events) {
  for (const w of windows.filter((w) => isMenuMode(w.mode)).reverse()) events.close(w.ref);
}

/** For each document, what closes the stack menus open in it, if any. */
const stackMenus = new WeakMap();

/** Escape closes them, whatever has the focus, and goes no further. */
function escapeClosesMenus(doc) {
  if (stackMenus.has(doc) || !doc.addEventListener) return;
  const keys = (e) => {
    const close = e.key === "Escape" && stackMenus.get(doc);
    if (!close) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    close();
  };
  doc.addEventListener("keydown", keys, true);
}

/** What each container last drew, and its size then (KEY-10). */
const drawnViews = new WeakMap();

/** The field typed into last, by reference, until the mouse is pressed. */
let typedField = null;
const typedDocs = new WeakSet();
function typedInto(el, ref) {
  typedField = ref;
  const doc = el.ownerDocument;
  if (typedDocs.has(doc)) return;
  typedDocs.add(doc);
  // A press in a text field moves the caret there and changes no control.
  doc.addEventListener("pointerdown", (e) => (typedField = e.target?.tagName === "TEXTAREA" ? e.target.dataset.ref : null), true);
}

/**
 * Is the text being typed all that a redraw would change (KEY-10)? The
 * field shows it already, and keeping its element keeps what the browser
 * remembers for undo (and saves a redraw for each key). Only just after
 * typing: a click may have changed a control the engine then put back, and
 * only a redraw shows that.
 */
function onlyTyped(container, last, now) {
  const el = container.ownerDocument.activeElement;
  const ref = typedField;
  if (!ref || el?.tagName !== "TEXTAREA" || el.dataset.ref !== ref || !container.contains(el)) return false;
  if (last.width !== now.width || last.height !== now.height) return false;
  let text = null;
  const key = (view) =>
    JSON.stringify(view, (name, value) => {
      // Where the selection is, as the person moved it (SEL-2); one a
      // script makes changes the view's selectionSeq too.
      if (name === "selection") return undefined;
      if (value?.ref !== ref || !value.props) return value;
      text = value.props.text;
      return { ...value, ref: undefined, props: { ...value.props, text: undefined } };
    });
  return key(last.view) === key(now.view) && text === el.value;
}

/** A browser's own cursors for the ones xTalk names (CUR-2). */
/**
 * A cursor drawn from an OXTide icon (TL-15): 24 pixels, black with a white
 * edge so it shows on any card. `box` is the path's left, top, width, and
 * height; `spot` the hot spot, as fractions of the square around the icon.
 */
function iconCursor(path, [x, y, w, h], [fx, fy], fallback) {
  const side = Math.max(w, h);
  const margin = side * 0.08;
  const left = x - (side - w) / 2 - margin;
  const top = y - (side - h) / 2 - margin;
  const size = side + 2 * margin;
  const px = (n) => Math.round(n * 10) / 10;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="${px(left)} ${px(top)} ${px(size)} ${px(size)}"><path d="${path}" fill="#000" stroke="#fff" stroke-width="${px(size / 14)}" paint-order="stroke"/></svg>`;
  const hot = (f) => Math.min(23, Math.round(((margin + f * side) / size) * 24));
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}") ${hot(fx)} ${hot(fy)}, ${fallback}`;
}

/** OXTide's Airbrush, bucket-outline, and Browse (TL-15). */
const SPRAY_PATH = "M136.4,381.72c0.09-1.51-0.54-1.98-1.74-2.85c-0.33-0.24-1.6-1.38-1.6-1.38s-0.36-1.61-1.35-2.6 c-0.1-0.1-0.98-0.18-1.04-0.24c-0.42,0-0.8,0-1.08,0c-0.75,0.6-2.33,0.2-2.33,0.2s-2.02-0.21-2.3-0.21 c-0.14,0.14-0.27,0.27-0.38,0.38c0,0.35,0,0.66,0,0.94c0.35,0.35,0.65,0.65,1,1c0.18,0,1.41-0.51,1.41-0.51l-0.17,1.54 c0,0-1.07,0.6-1.22,0.6c-1.43,1.39-1.66,2.82-1.66,2.82l-1.97,1.93c0,0-0.26,18.46-0.26,22.77c0.56,0.57,1.05,1.08,1.53,1.58 c4.59,0,9.15,0,13.71,0c0.51-0.51,1.02-1.01,1.54-1.54c0-7.76,0-14.34,0-22.21C138.23,383.65,136.57,381.99,136.4,381.72z  M126.54,379.24c2.64,0.11,4.08,0.11,6.75,0c0,0.03-0.2,1.2-0.19,1.18c-0.37,0.26-0.7,0.48-1.09,0.75c-1.19,0.2-2.44,0.44-4.16,0 c-0.44-0.45-0.87-0.88-1.31-1.33C126.54,379.68,126.54,379.49,126.54,379.24z M135.46,405.53h-11.61l-0.09-21.23l1.74-1.48 l4.61,0.36l4.69-0.36l1.53,2.18c0,0-4.83,1.01-6.05,1.01c-0.54,0.54-0.94,0.94-1.45,1.45c0,3.68,0,7.56,0,11.4 c0.54,0.54,1.08,1.08,1.7,1.7c1.12-0.15,5.94-0.29,5.94-0.29l-0.19,3.95L135.46,405.53z M135.04,395.58 c-0.3,0.45-0.79,0.53-1.3,0.53c-0.49,0-0.99-0.05-1.47-0.14c-0.43-0.08-0.9-0.18-1.22-0.5c-0.25-0.25-0.35-0.61-0.32-0.95 c-0.06-0.09-0.11-0.2-0.11-0.32c-0.01-0.31,0.28-0.61,0.59-0.59c0.01,0,0.02,0,0.04,0c0.13-0.12,0.28-0.23,0.45-0.3 c0.44-0.18,0.92-0.14,1.38-0.08c0.06,0.01,0.11,0.02,0.17,0.03c0.15-0.29,0.48-0.43,0.81-0.25c0.03,0.01,0.05,0.04,0.07,0.05 c0.16-0.17,0.38-0.29,0.66-0.31c0.35-0.03,0.56,0.29,0.59,0.59c0.04,0.35-0.11,0.64-0.34,0.86 C135.2,394.64,135.32,395.16,135.04,395.58z M135.16,397.42c0.01,0.32-0.28,0.59-0.59,0.59c-0.49,0-0.98,0.03-1.46,0.08 c-0.07,0.01-0.13,0.02-0.2,0.02c-0.02,0-0.02,0-0.03,0c-0.01,0-0.01,0-0.04,0.01c-0.11,0.02-0.23,0.03-0.34,0.05 c-0.25,0.04-0.49,0.09-0.73,0.15c-0.33,0.07-0.63-0.1-0.73-0.42c-0.1-0.3,0.11-0.66,0.42-0.73c1.02-0.23,2.08-0.36,3.13-0.36 C134.9,396.82,135.14,397.1,135.16,397.42z M130.88,389.06c-0.01-0.31,0.28-0.61,0.59-0.59c0.92,0.04,1.68-0.04,2.55-0.27 c0.47-0.12,0.81,0.29,0.73,0.73c-0.03,0.15-0.08,0.28-0.15,0.42c0.25,0.05,0.46,0.19,0.55,0.5c0.1,0.35-0.15,0.7-0.48,0.8 c-0.2,0.06-0.43-0.01-0.59-0.14c-0.13,0.01-0.27,0.01-0.4,0.02c-0.21,0.01-0.42,0.02-0.63,0.03c-0.61,0.16-1.25,0.14-1.88,0.09 c-0.33-0.03-0.58-0.25-0.59-0.59c-0.01-0.29,0.21-0.5,0.48-0.57C130.96,389.37,130.89,389.23,130.88,389.06z M123.07,374.75c-0.77,0-0.77,1.19,0,1.19 C123.83,375.94,123.83,374.75,123.07,374.75z M122.09,372.52c-0.77,0-0.77,1.19,0,1.19 C122.85,373.71,122.85,372.52,122.09,372.52z M120.88,376.33c-0.77,0-0.77,1.19,0,1.19 C121.65,377.52,121.65,376.33,120.88,376.33z M120.54,374.06c-0.77,0-0.77,1.19,0,1.19 C121.31,375.25,121.31,374.06,120.54,374.06z M120.77,370.43c-0.77,0-0.77,1.19,0,1.19 C121.54,371.62,121.54,370.43,120.77,370.43z M119.38,372.15c-0.77,0-0.77,1.19,0,1.19 C120.14,373.34,120.14,372.15,119.38,372.15z M118.49,374.54c-0.77,0-0.77,1.19,0,1.19 C119.26,375.73,119.26,374.54,118.49,374.54z M118.57,377.21c-0.77,0-0.77,1.19,0,1.19 C119.33,378.39,119.33,377.21,118.57,377.21z M118.82,369.07c-0.77,0-0.77,1.19,0,1.19 C119.59,370.26,119.59,369.07,118.82,369.07z M117.48,370.95c-0.77,0-0.77,1.19,0,1.19 C118.25,372.13,118.25,370.95,117.48,370.95z M116.57,373.17c-0.77,0-0.77,1.19,0,1.19 C117.34,374.36,117.34,373.17,116.57,373.17z M116.23,375.65c-0.77,0-0.77,1.19,0,1.19 C117,376.84,117,375.65,116.23,375.65z M116.35,378.16c-0.77,0-0.77,1.19,0,1.19 C117.12,379.35,117.12,378.16,116.35,378.16z";
const BUCKET_PATH = "M145.65,449.76c-0.57-5.43,1.38-3.67,1.38-6.32c0-2.65-1.51-6.57-2.12-6.97c-0.74-0.49-1.14-1.23-1.75-1.79 c-0.57-0.52-0.8-1.65-3.74-1.93s-4.65-2.22-4.65-2.3c-0.56-0.63-1.92-2.18-1.92-2.18s-0.26-1.61-0.26-1.75 c-1.89-5.7-6.98-3.88-8.06-2.78c-4.43,4.53-0.31,8.35-0.31,8.35l-9.85,10.19c0,0,0,1.19,0,1.62c0.3,0.44,11.39,11.5,11.39,11.5 h1.47l13.77-13.56c0,0-0.08,1.61,1.17,2.61c-1.27,6.65-0.66,10.34,0,10.95c1.34,0.95,2.1,0.95,1.5-2.29 c-0.59-3.25-0.35-4.91-0.15-5.02c0.38-0.21,0.46,1.74,0.89,2.42c0.55,0.88,1.43,0.55,1.63,0.01 C146.12,450.38,145.53,449.83,145.65,449.76z M131.14,437.9c0.44-0.19,1.31-0.12,0.94,0.73c-0.37,0.85-1.22,0.45-1.37,0.14 C130.56,438.46,130.7,438.09,131.14,437.9z M124.54,426.82c0.45-1.43,2-2.56,3.36-2.35c2.35,0.37,2.13,2.34,2.13,2.34l-4.25,4.15 C125.78,430.96,123.36,430.55,124.54,426.82z M138.38,442.37c0,0.11-11.86,11.13-11.86,11.13l-10.42-10.57l13.02-12.87 c0,0,0.94-1.03,1.2-0.8c0.18,0.16,0.18,7.08,0.18,7.08s-1.15,1.17-1.24,1.43c-0.32,0.92-0.21,1.57,0.1,2.03 c0.57,0.85,1.8,1.04,2.18,1.05c0.69,0.01,2.34-0.5,2.51-2.07s-1.15-2.26-1.32-2.26c-0.03-0.03-0.08-5.8-0.08-5.8l1.15,0.73 l4.36,4.64c0,0,1.46,1.41,2.01,2.28C140.21,438.42,139.09,441.54,138.38,442.37z";
const HAND_PATH = "M125.19,233.62l-0.58,13.67c0,0-5.04-3.83-5.34-4.55c-0.26,0-2.39-0.43-3.32,0.4c-1.04,0.92-0.88,3.11-0.88,3.21 c0.31,0.68,3.33,2.87,3.33,2.87l0.8,3.32c0,0,1.11,1.12,1.22,1.39c0.31,0.11,0.17,2.6,1.53,4.89c1.16,1.96,5,4.32,5.04,4.32 c0.72-0.78-1.94-3.7-3.04-5.97c-1.29-2.65-2.31-5.11-3.12-4.41c-0.07-4.8-1.89-4.02-1.89-4.02s-2.18-2.38-1.83-3.25 c1.06-2.62,6.68,3.87,7.31,4.61c0,0.51,0.69,2.29,1.22,2.29c0.53,0,0.56-4.29,0.72-4.44c0-6.18,0.51-14.78,0.51-14.78 s0.85-0.91,1.65-0.99c0.8-0.08,1.54,1.84,1.54,1.84l-0.13,13.34c0,0,1.82-1.34,2.35-2.31c0.59-1.08,1.82-0.49,2.23,1.34 c0,0.3,0.24,2.12,0.79,2.08c0,0,0.1-3.74,2.41-3.34c0.19,0,0.38,0,0.54,0c0.6,1.55,0.35,4.51,0.35,4.51s0.61,0.7,0.85,0.97 c0.16,0,1.24-2.71,1.24-3.02c0.68-3.43,2.56,0.35,2.56,0.35s-0.36,3.9-0.92,6.06c-0.56,2.16-2.31,4.78-2.31,4.78 s-1.03,4.62-0.79,4.89c0.16,0,4.46-5.17,4.89-7.52c0.62-3.36,0.68-7.37,0.68-8.11c0-1.24-2.59-4.93-4.75-3.2 c0,0-0.72-1.2-1.84-1.56c-0.67-0.22-2.39,0.68-2.39,0.68s-1.09-1.54-1.65-1.57c-0.62-0.03-2.51,0.09-2.51,0.09l-0.1-7.53 c0,0-0.3-3.92-2.54-3.92C125.94,231.05,125.19,233.62,125.19,233.62z";

const CURSORS = {
  none: "none",
  watch: "wait",
  arrow: "default",
  cross: "crosshair",
  hand: "pointer",
  ibeam: "text",
  plus: "cell",
  help: "help",
  // Tool cursors the engine names (TL-15): the spray lands about its cloud,
  // the paint about the bucket's drip, the hand presses with its fingertip.
  spray: iconCursor(SPRAY_PATH, [115.65, 369.07, 22.84, 38.62], [0.29, 0.15], "crosshair"),
  bucket: iconCursor(BUCKET_PATH, [114.37, 422.57, 32.66, 33.38], [0.88, 0.98], "crosshair"),
  browse: iconCursor(HAND_PATH, [115.06, 231.03, 29.74, 32.64], [0.44, 0.03], "pointer"),
};

/** A cursor from the view as CSS, or "". A picture's hot spot is counted
 *  from 1, and CSS counts from 0. */
export function cursorCss(cursor) {
  if (!cursor) return "";
  if (typeof cursor === "string") return CURSORS[cursor] ?? "";
  const [x, y] = String(cursor.hotSpot).split(",").map((n) => Math.max(0, (Number(n) || 1) - 1));
  return `url("${cursor.src}") ${x} ${y}, auto`;
}

/**
 * PNT-24 (maintainer, 2026-12-22): with Caps Lock on, the paint tools show
 * a precise crosshair instead of their shape or icon, as Photoshop and
 * other image editors do. Every key and mouse event says whether Caps
 * Lock is on, so the class follows it with no polling.
 */
function watchCapsLock(doc) {
  if (doc.xtWatchingCaps) return;
  doc.xtWatchingCaps = true;
  const follow = (e) => {
    const on = e.getModifierState?.("CapsLock") ?? false;
    const root = doc.documentElement;
    if (root.classList.contains("xt-caps-lock") !== on) root.classList.toggle("xt-caps-lock", on);
  };
  for (const type of ["keydown", "keyup", "pointermove", "pointerdown"]) doc.addEventListener(type, follow, { capture: true, passive: true });
}

/**
 * Show the cursor a script set over everything, and the defaultCursor over
 * the cards (CUR-1). Apart from the drawing, so a cursor that changes, such
 * as the busy one, draws nothing again.
 */
export function showCursor(doc, view, developing = false) {
  const root = doc.documentElement;
  watchCapsLock(doc);
  // TL-15: the browse tool's hand is shown over the cards on the
  // development page only; a standalone keeps the arrow, as OpenXTalk.
  const browse = view?.toolCursor === "browse";
  const tool = browse ? "" : cursorCss(view?.toolCursor);
  const hand = browse && developing ? cursorCss("browse") : "";
  for (const [name, css] of [["xt-cursor", cursorCss(view?.cursor)], ["xt-default-cursor", cursorCss(view?.defaultCursor)], ["xt-tool-cursor", tool], ["xt-browse-cursor", hand]]) {
    root.classList.toggle(name, !!css);
    if (root.style.getPropertyValue(`--${name}`) !== css) root.style.setProperty(`--${name}`, css);
  }
}

/** Texts of parts, to compare them: a card's worth takes a while to write,
 *  and most are the same objects as before (BKD-7). */
const partTexts = new WeakMap();
function partText(part, typed = false) {
  const write = (props) => JSON.stringify({ ...part, props, selection: undefined });
  if (typed) return write({ ...part.props, text: undefined });
  let text = partTexts.get(part);
  if (text === undefined) partTexts.set(part, (text = write(part.props)));
  return text;
}

/** The kinds of part that can be drawn again alone, beside a field. */
const ALONE = new Set(["button", "field", "graphic", "image", "scrollbar"]);

/** A group's own properties as text, without what is in it. */
const groupTexts = new WeakMap();
function groupText(part) {
  let text = groupTexts.get(part);
  if (text === undefined) groupTexts.set(part, (text = JSON.stringify({ ...part, parts: undefined })));
  return text;
}

/**
 * How a part is drawn, as text, apart from where it is and what is in it:
 * the same text means that its element can stay (BKD-10). Places inside a
 * group are from the group's corner, so moving a group changes nothing in it.
 */
function drawnText(d) {
  const { source, children, box, visible, scroll, style, ...rest } = d;
  const plain = !d.gradients && !d.textFill;
  return JSON.stringify([rest, plain ? { ...style, ...Object.fromEntries(RECOLORED.map((k) => [k, undefined])) } : style]);
}

/** What can be set again on a drawn element as it is (BKD-14): `build` only
 *  puts these on it, and makes nothing else from them. */
const RECOLORED = ["color", "caretColor", "accentColor", "background"];

/** Put a part's element where it is now, shown or not, in its colors now,
 *  and else as it `was`. */
function movePart(el, d, was) {
  for (const k of RECOLORED) if (was.style[k] !== d.style[k]) el.style[k] = d.style[k] ?? "";
  Object.assign(el.style, { left: `${d.box.left}px`, top: `${d.box.top}px`, width: `${d.box.width}px`, height: `${d.box.height}px` });
  el.hidden = !d.visible;
  if (d.source) sources.set(el, d.source);
  if (d.scrolls) el.xtScroll = d.scroll;
}

/**
 * Draw only the parts that changed, when nothing else has (WIN-43,
 * maintainer 2026-12-22: palette buttons that show a border while the
 * mouse is on them redrew every window each time, about 60 ms with the
 * IDE open). While the person types in a field, it is the other parts,
 * such as a list kept up to date by the field's textChanged (KEY-11); the
 * field keeps its element, so it keeps its undo, its scroll, and its
 * caret. A part selected for editing, whose handles are drawn apart from
 * it, isn't drawn alone. False if more has changed, and nothing was drawn.
 */
function drawnBeside(container, last, now, events) {
  const doc = container.ownerDocument;
  const el = doc.activeElement;
  const typing = typedField && el?.tagName === "TEXTAREA" && el.dataset.ref === typedField && container.contains(el);
  const ref = typing ? typedField : null;
  if (last.width !== now.width || last.height !== now.height || Number(now.view?.userLevel ?? 5) < 2) return false;
  // The view with each part on a card as just its reference, and the parts.
  // A part the engine kept is the very same object (BKD-7), and so is its
  // text.
  const split = (view) => {
    const parts = new Map();
    const groups = new Set();
    let selection = "";
    const rest = JSON.stringify(view, (name, value) => {
      // Where the person moved the typed field's selection (SEL-2).
      if (name === "selection" && ref) return undefined;
      if (!value?.ref || !value.props) return value;
      // BKD-10: a group by itself, and then what is in it.
      if (value.kind === "group" && value.parts) {
        groups.add(value.ref);
        parts.set(value.ref, groupText(value));
        return { part: value.ref, parts: value.parts };
      }
      if (!ALONE.has(value.kind)) return value;
      if (value.selection !== undefined) selection = `${value.ref} ${value.selection}`;
      parts.set(value.ref, value.ref === ref ? partText(value, true) : partText(value));
      return { part: value.ref };
    });
    return { rest, parts, groups, selection };
  };
  // The last one was worked out when it was drawn, except while typing.
  const [a, b] = [(!ref && last.split) || split(last.view), split(now.view)];
  if (!ref) now.split = b;
  if (a.rest !== b.rest || a.parts.get(ref) !== b.parts.get(ref)) return false;
  const changed = new Set([...b.parts.keys()].filter((r) => a.parts.get(r) !== b.parts.get(r)));
  // KEY-17: only where the person put the caret, which the field they are in
  // shows already. One a script made has a selectionSeq of its own (SEL-2),
  // so the rest differs. Drawing all of it again put a new field in place of
  // the one being typed in, if the typing began first.
  if (!changed.size) return !!ref || (a.selection !== b.selection && el?.dataset?.ref === b.selection.split(/ [^ ]*$/)[0] && container.contains(el));
  // Selected, before or now: its handles are drawn with the card.
  const selected = (json) => /"selected":(true|"true")/.test(json ?? "");
  for (const r of changed) if (selected(a.parts.get(r)) || selected(b.parts.get(r))) return false;
  const found = [];
  const moved = [];
  // Outside typing (WIN-43): not the part being pressed, which the full
  // redraw finds again; not a part with handles of its own (GRC-6,
  // GRD-7), drawn beside it; and in a window being edited, only a part
  // that works as in Browse there (EDM-3), as a palette's buttons do.
  // In groups too (BKD-8), whose parts are drawn inside them; but not where
  // Tab stops once in the group (GRP-8), which is set for all its parts.
  const within = (parts) => parts.flatMap((d) => (d.children && !d.tabGroup && d.traversal !== false ? [d, ...within(d.children)] : [d]));
  const elements = new Map();
  for (const el of container.querySelectorAll(".xt-card [data-ref]")) {
    const holder = el.parentElement;
    if (changed.has(el.dataset.ref) && !elements.has(el.dataset.ref) && (holder.classList.contains("xt-card") || holder.classList.contains("xt-group"))) {
      elements.set(el.dataset.ref, el);
    }
  }
  // How those in a group that changed were drawn until now.
  const before = new Map();
  if ([...changed].some((r) => b.groups.has(r))) {
    for (const w of describeWindows(last.view)) for (const d of within(w.parts)) if (changed.has(d.ref)) before.set(d.ref, d);
  }
  for (const w of describeWindows(now.view)) {
    for (const d of within(w.parts)) {
      if (d.ref === ref && d.text !== el.value) return false;
      if (!changed.delete(d.ref)) continue;
      const was = before.get(d.ref);
      if (was && elements.has(d.ref) && !d.scriptColors && !d.effects && drawnText(was) === drawnText(d)) {
        const sized = was.box.width !== d.box.width || was.box.height !== d.box.height;
        if (d.kind === "group" || (!sized && was.scroll === d.scroll)) {
          moved.push([elements.get(d.ref), d, was]);
          continue;
        }
      }
      // Anything else new about a group is drawn with its card.
      if (d.kind === "group") return false;
      if (!ref && pressing?.ref === d.ref) return false;
      if (!ref) {
        if ((w.editing || w.creating || w.painting) && !d.browse) return false;
        if (d.editPoints || d.gradientEdit || /"editmode":"(?!none")[a-z]/i.test(b.parts.get(d.ref) ?? "")) return false;
      }
      const old = elements.get(d.ref);
      // Its colors are drawn in a layer of their own beside it (IDE-8).
      if (!old || d.scriptColors) return false;
      found.push([old, d]);
    }
  }
  // Something not on a card, such as a menu in a menubar.
  if (changed.size) return false;
  for (const [el, d, was] of moved) movePart(el, d, was);
  for (const [old, d] of found) {
    const drawn = build(doc, d, events);
    drawn.inert = old.inert;
    // The keyboard stays with a part drawn again (EVT-3), so a held arrow
    // key goes on moving a slider; the person never left it.
    // So does the caret or selection of a styled field, whose text was the
    // same or typed into.
    // A combo box's text has the focus inside its part, which may itself
    // be in a group (MNU-43).
    const typedIn = old.contains(doc.activeElement) ? doc.activeElement.closest(".xt-menumode-combobox") : null;
    const holder = old === doc.activeElement ? old : typedIn;
    const selection = holder && (holder.insertTyped || typedIn) ? [holder.selectionStart, holder.selectionEnd] : null;
    // Before the old one goes: leaving the page isn't the person leaving it.
    restoring = Boolean(holder);
    old.replaceWith(drawn);
    if (holder) {
      const again = holder === old ? drawn : drawn.querySelector(`[data-ref="${CSS.escape(holder.dataset.ref)}"]`);
      again?.focus();
      if (selection) again?.setSelectionRange?.(...selection);
    }
    restoring = false;
    if (drawn.classList.contains("xt-field") || drawn.classList.contains("xt-scrolls")) placeScroll(drawn, events);
    for (const inner of drawn.querySelectorAll?.(".xt-field, .xt-scrolls") ?? []) placeScroll(inner, events);
  }
  // Once everything in it has its place.
  for (const [el, d] of moved) if (d.scrolls) placeScroll(el, events);
  return true;
}

/**
 * Draw every open stack as a window in `container`, the screen. `events`
 * has `send` and `set` (as for `render`), and `focus(ref)`, `move(ref,
 * rect)`, and `close(ref)` for window actions.
 */
export function renderScreen(container, view, events) {
  notePresses(container.ownerDocument);
  const doc = container.ownerDocument;
  const last = drawnViews.get(container);
  const now = { view, width: container.clientWidth, height: container.clientHeight };
  drawnViews.set(container, now);
  // FNT-5: new pseudoFonts change every text drawn in one, so all is drawn.
  const fontsChanged = setPseudoFonts(view?.pseudoFonts);
  if (last && !fontsChanged && (onlyTyped(container, last, now) || drawnBeside(container, last, now, events))) return;
  const all = describeWindows(view);
  // Minimized windows are not drawn; they wait in the taskbar.
  const windows = all.filter((w) => !w.iconic);
  const minimized = all.filter((w) => w.iconic);
  const modal = windows.findLast((w) => w.mode === "modal");
  const firstMenu = windows.find((w) => isMenuMode(w.mode));
  if (firstMenu) escapeClosesMenus(doc);
  if (firstMenu || stackMenus.has(doc)) {
    stackMenus.set(doc, firstMenu ? () => closeStackMenus(windows, events) : null);
  }
  const screen = doc.createElement("div");
  screen.className = "xt-screen";
  const size = { width: container.clientWidth, height: container.clientHeight - (minimized.length ? TASKBAR_HEIGHT : 0) };
  setToolTipDelay(view?.toolTipDelay ?? 500);
  // The backdrop (BDR-1): a borderless layer behind every window, covering
  // what is behind the program, for a presentation or a kiosk. A click on
  // it goes to the current card as mouseDownInBackdrop and
  // mouseUpInBackdrop, as LiveCode sends them.
  if (view?.backdrop) {
    const back = doc.createElement("div");
    back.className = "xt-backdrop";
    back.style.background = cssColor(view.backdrop);
    back.style.zIndex = "0";
    // BDR-2: hidden while another program is in front (the page is marked
    // `xt-away` then).
    if (isTrue(view.hideBackdrop)) back.dataset.hide = "true";
    const card = view.card?.ref;
    if (card) {
      back.addEventListener("mousedown", (e) => events.send(card, "mouseDownInBackdrop", [String(mouseButton(e))]));
      back.addEventListener("mouseup", (e) => events.send(card, "mouseUpInBackdrop", [String(mouseButton(e))]));
    }
    screen.append(back);
  }
  for (const [i, w] of windows.entries()) {
    if (w === firstMenu) {
      // A press anywhere but in the menus closes them, choosing nothing
      // (MNU-28), and does nothing else.
      const shade = doc.createElement("div");
      shade.className = "xt-menu-shade";
      shade.style.zIndex = String(3 * i + 1);
      shade.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        closeStackMenus(windows, events);
      });
      screen.append(shade);
    }
    if (w === modal) {
      // Dim everything behind a modal window; it takes no clicks.
      const shade = doc.createElement("div");
      shade.className = "xt-modal-shade";
      shade.style.zIndex = String(3 * i + 1);
      screen.append(shade);
    }
    const frame = w.fullscreen ? buildFullscreen(doc, w, events, size) : buildWindow(doc, w, events, size);
    // Explicit stacking, so players and browsers (in their own layer) sit
    // just above their window and below the windows in front (PRT-11).
    frame.style.zIndex = String(3 * i + 2);
    // Behind a modal window, windows can't be used until it closes.
    if (modal && w !== modal && !isMenuMode(w.mode)) frame.inert = true;
    screen.append(frame);
  }
  if (minimized.length) {
    const bar = doc.createElement("div");
    bar.className = "xt-taskbar";
    bar.setAttribute("role", "toolbar");
    bar.setAttribute("aria-label", "Minimized windows");
    for (const w of minimized) {
      const b = doc.createElement("button");
      b.type = "button";
      b.className = "xt-task";
      b.textContent = w.title;
      b.title = `Restore ${w.title}`;
      b.addEventListener("click", () => events.restore(w.ref));
      bar.append(b);
    }
    screen.append(bar);
  }
  // Keep the keyboard focus and the text cursor across the redraw: the
  // focused field is found again by its reference (EVT-3). No openField
  // is sent for this: the person never left the field.
  const active = doc.activeElement?.closest?.("[data-ref]");
  const ref = active && container.contains(active) ? active.dataset.ref : null;
  // Only in what has text: a slider's selectionStart is null, and setting
  // a selection there is an error.
  const selection = ref && typeof active.selectionStart === "number" ? [active.selectionStart, active.selectionEnd] : null;
  // SEL-14: every other field keeps its selection too, as a field does
  // without the focus, while its text is the same: a click on a list that
  // selects a line of another field mustn't lose it to the next redraw.
  const kept = [];
  for (const el of container.querySelectorAll(":scope > .xt-screen [data-ref]")) {
    if (el !== active && typeof el.selectionStart === "number" && (el.selectionStart || el.selectionEnd)) {
      kept.push([el.dataset.ref, el.value, el.selectionStart, el.selectionEnd]);
    }
  }
  // Each window's card as it was, for a visual effect (VFX-3).
  // Copying a card takes a while, so only when there is an effect to play.
  const before = new Map();
  const effectSeq = view?.transitionSeq === undefined ? null : String(view.transitionSeq);
  const hasEffect = effectSeq !== null && effectSeq !== shownEffect;
  for (const frame of hasEffect ? container.querySelectorAll(".xt-window") : []) {
    const card = frame.querySelector(".xt-card");
    if (card && frame.dataset.ref) before.set(frame.dataset.ref, copyOfCard(card));
  }
  // At Browsing (user level 1) the person can't type into fields; scripts
  // still can (ULV-4).
  if (Number(view?.userLevel ?? 5) < 2) {
    for (const field of screen.querySelectorAll(".xt-field, .xt-combo-text")) field.readOnly = true;
  }
  restoring = true;
  try {
    // Replace only the screen: players and browsers beside it stay
    // (PRT-11), so a redraw never restarts a video or reloads a page.
    const old = container.querySelector(":scope > .xt-screen");
    if (old) old.replaceWith(screen);
    else container.prepend(screen);
    for (const [r, value, a, b] of kept) {
      const again = screen.querySelector(`[data-ref="${CSS.escape(r)}"]`);
      if (again?.value === value && "setSelectionRange" in again) again.setSelectionRange(a, b);
    }
    if (ref) {
      const again = screen.querySelector(`[data-ref="${CSS.escape(ref)}"]`);
      again?.focus();
      if (again && selection && "setSelectionRange" in again) again.setSelectionRange(...selection);
    }
    // What scrolls first, so an effect shows it in its place.
    for (const field of screen.querySelectorAll(".xt-field, .xt-scrolls")) placeScroll(field, events);
    // A visual effect from the engine: draw it once (VFX-3).
    if (hasEffect) {
      shownEffect = effectSeq;
      // On the page's first drawing there is no old card, so nothing runs.
      const frame = screen.querySelector(".xt-window.xt-top");
      const old = frame && before.get(frame.dataset.ref);
      const card = frame?.querySelector(".xt-card");
      if (old && card && view.transitionRect) playInRect(String(view.transition), old, card, view.transitionRect);
      else if (old && card) playEffects(String(view.transition), old, card);
    }
    if (completing && doc.activeElement?.dataset?.ref !== completing.ref) closeChoices();
    // After any effect has started, so its animation is seen and players
    // and browsers wait for it (PRT-11).
    // PLY-9: a video site's player loads only where web addresses may
    // be used (URL-3, user level 6).
    container.dataset.userLevel = String(view?.userLevel ?? 6);
    syncEmbeds(container, events);
    // A selection a script made (select, find): show it once (SEL-2).
    const seq = String(view?.selectionSeq ?? "0");
    if (seq !== shownSelection) {
      shownSelection = seq;
      const chosen = selectedField(view);
      const field = chosen && screen.querySelector(`[data-ref="${CSS.escape(chosen.ref)}"]`);
      if (field) {
        const [a, b] = String(chosen.selection).split(",").map(Number);
        // A list isn't an editor, so it has no selection to set: its
        // hilitedLine, drawn already, shows the line (SEL-23).
        if (typeof field.value === "string" && "setSelectionRange" in field) {
          field.focus();
          field.setSelectionRange(toUnits(field.value, a), toUnits(field.value, b));
          showCaretLine(field);
        }
      }
    }
  } finally {
    restoring = false;
  }
}

/** A position in UTF-16 units (as the browser counts) as characters
 *  (code points, as the engine counts), and back (SEL-2). */
function toChars(text, units) {
  return [...text.slice(0, units)].length;
}
function toUnits(text, chars) {
  return [...text].slice(0, chars).join("").length;
}

/**
 * Scroll a field so the line its selection starts in can be seen: a browser
 * does it as the person types, but not for a selection a script makes. Only
 * lines that don't wrap can be counted.
 */
function showCaretLine(field) {
  const style = field.tagName === "TEXTAREA" && field.ownerDocument.defaultView.getComputedStyle(field);
  if (!style || !["pre", "nowrap"].includes(style.whiteSpace)) return;
  const height = parseFloat(style.lineHeight) || parseFloat(style.fontSize) * 1.2;
  const top = (field.value.slice(0, field.selectionStart).split("\n").length - 1) * height;
  if (top >= field.scrollTop && top + 2 * height <= field.scrollTop + field.clientHeight) return;
  field.scrollTop = Math.max(0, top - field.clientHeight / 3);
}

/** Messages being handled, by field and name: true once another is due. */
const telling = new Map();

/**
 * Tell a field's script of what the person did there, if it hears the
 * message. While its handler runs, any number more become one (KEY-11).
 */
function tellField(ref, message, events) {
  const key = `${message} ${ref}`;
  if (telling.has(key)) {
    telling.set(key, true);
    return;
  }
  if (!events.heard?.(ref, message)) return;
  telling.set(key, false);
  Promise.resolve(events.send(ref, message)).finally(() => {
    const again = telling.get(key);
    telling.delete(key);
    if (again) tellField(ref, message, events);
  });
}

/** Where the selection was last reported to be, by field. */
const reported = new Map();

/** The last selection a script made that the page has shown (SEL-2). */
let shownSelection = "0";

/** True while a redraw puts the focus back, so no field messages are sent. */
let restoring = false;

/**
 * The fields the person is in, by reference, with their text when they
 * came in. Kept here, not on the element, because a redraw replaces the
 * element while the person is still typing in the field.
 */
const openFields = new Map();

/** The last visual effect drawn (VFX-3); null before any. */
let shownEffect = null;

/** How long each speed takes, in milliseconds. */
const SPEED_MS = { "very slow": 1600, slow: 1000, normal: 600, fast: 300, "very fast": 150 };

/**
 * Draw the visual effects of one card change, one after another (VFX-10):
 * `shrink to center to black; stretch from center`. Each ends on the new
 * card, or on an image in its place: black, white, gray, or the card
 * inverted.
 */
/** How far what scrolls in a copied card is scrolled, which copying loses. */
const copiedScrolls = new WeakMap();

function copyOfCard(card) {
  const copy = card.cloneNode(true);
  const scrolled = [];
  const copies = copy.querySelectorAll(".xt-field, .xt-scrolls");
  for (const [i, el] of card.querySelectorAll(".xt-field, .xt-scrolls").entries()) {
    if (el.scrollLeft || el.scrollTop) scrolled.push([copies[i], el.scrollLeft, el.scrollTop]);
  }
  copiedScrolls.set(copy, scrolled);
  return copy;
}

/** Once the copy is in the page: what isn't can't scroll. */
function scrollCopy(copy) {
  for (const [el, left, top] of copiedScrolls.get(copy) ?? []) Object.assign(el, { scrollLeft: left, scrollTop: top });
}

/**
 * An effect in a rect of the card (VFX-16): two boxes of that size, over the
 * card, each show their part of a copy of it, the old and the new, and the
 * effect plays between the boxes as it does between whole cards.
 */
async function playInRect(effects, old, card, rect) {
  const r = parseRect(rect);
  const doc = card.ownerDocument;
  const copy = copyOfCard(card);
  const stage = doc.createElement("div");
  stage.className = "xt-effect-rect";
  const size = { position: "absolute", width: `${r.width}px`, height: `${r.height}px` };
  Object.assign(stage.style, size, { left: "0", top: "0", overflow: "clip", pointerEvents: "none", zIndex: "1", zoom: card.style.zoom });
  const [from, to] = [old, copy].map((shown) => {
    const box = doc.createElement("div");
    Object.assign(box.style, size, { left: "0", top: "0", overflow: "clip", background: getComputedStyle(card).backgroundColor });
    Object.assign(shown.style, { position: "absolute", left: `${-r.left}px`, top: `${-r.top}px`, margin: "0", zoom: "" });
    for (const el of [shown, ...shown.querySelectorAll("[data-ref]")]) el.removeAttribute("data-ref");
    box.append(shown);
    stage.append(box);
    return box;
  });
  card.parentElement.append(stage);
  for (const shown of [old, copy]) scrollCopy(shown);
  // To its place, whatever the card's scale.
  const scale = Number(card.dataset.scale) || 1;
  const [on, at] = [card.getBoundingClientRect(), stage.getBoundingClientRect()];
  stage.style.left = `${r.left + (on.left - at.left) / scale}px`;
  stage.style.top = `${r.top + (on.top - at.top) / scale}px`;
  try {
    await playEffects(effects, from, to);
  } finally {
    stage.remove();
  }
}

async function playEffects(effects, old, card) {
  let from = old;
  for (const each of effects.split("; ")) {
    const [, effect, image] = /^(.*?)(?: to (black|white|gray|inverse))?$/.exec(each);
    // After an effect that ended on the card, the next starts from it.
    from ??= card.cloneNode(true);
    const to = image ? finalImage(image, card) : card;
    if (image) card.parentElement.append(to);
    try {
      await playEffect(effect, from, to);
    } catch {
      // The screen was drawn anew in the middle of the effect.
    }
    from.remove();
    from = image ? to : null;
  }
  from?.remove();
}

/** What an effect `to black` (or white, gray, inverse) ends on. */
function finalImage(image, card) {
  const to = image === "inverse" ? card.cloneNode(true) : document.createElement("div");
  for (const el of [to, ...to.querySelectorAll("[data-ref]")]) el.removeAttribute("data-ref");
  Object.assign(to.style, {
    position: "absolute", left: `${card.offsetLeft}px`, top: `${card.offsetTop}px`, margin: "0",
    width: `${card.offsetWidth}px`, height: `${card.offsetHeight}px`, pointerEvents: "none", zIndex: "1",
  });
  if (image === "inverse") to.style.filter = "invert(1)";
  else to.style.background = image === "gray" ? "#808080" : image;
  return to;
}

/**
 * Draw a visual effect between the card as it was (`old`, a copy) and the
 * card as it is now (VFX-3): the copy is laid over the new card in the
 * window, both are animated with the Web Animations API, and the copy is
 * removed at the end. Effects that reveal the new card keep the old one
 * on top; those that bring the new card in put it on top. Gives a promise
 * for its end.
 */
export function playEffect(effect, old, card) {
  // The engine writes the speed last: "very slow", "slow", "fast", ...
  let rest = effect.split(" ");
  let speed = "normal";
  const lastTwo = rest.slice(-2).join(" ");
  if (rest.length > 2 && (lastTwo === "very slow" || lastTwo === "very fast")) {
    speed = lastTwo;
    rest = rest.slice(0, -2);
  } else if (rest.length > 1 && (rest.at(-1) === "slow" || rest.at(-1) === "fast")) {
    speed = rest.at(-1);
    rest = rest.slice(0, -1);
  }
  const name = rest[0] === "barn" ? "barn door" : rest[0];
  const way = rest[rest.length - 1];
  const ms = SPEED_MS[speed] ?? 600;
  if (name === "plain") return;
  // The old card sits exactly over the new one, inside the window.
  Object.assign(old.style, {
    position: "absolute",
    left: `${card.offsetLeft}px`,
    top: `${card.offsetTop}px`,
    margin: "0",
    pointerEvents: "none",
  });
  old.removeAttribute("data-ref");
  for (const el of old.querySelectorAll("[data-ref]")) el.removeAttribute("data-ref");
  if (card.style.position !== "absolute") card.style.position = "relative";
  // While the cards move, the window behind them takes the old card's own
  // surface, so the pixel or so of anti-aliasing at their edges (the window
  // may sit at a fraction of a pixel) never shows the window's color as a
  // light line (VFX-3; seen in dark mode).
  const frame = card.parentElement;
  const frameBackground = frame.style.background;
  // Moving, turning, or growing cards stay inside the stack's window
  // (VFX-12): it clips them at its edges and rounded corners, and its title
  // bar and menubar are drawn above them. Only while the effect plays, so
  // the resize edges outside the frame come back after it.
  const frameOverflow = frame.style.overflow;
  frame.style.overflow = "clip";
  const restore = () => {
    frame.style.background = frameBackground;
    frame.style.overflow = frameOverflow;
  };
  // (Its color is known only once it is in the page.) A flip shows much of
  // the window, so there it is darker than the card.
  frame.append(old);
  scrollCopy(old);
  const surface = getComputedStyle(old).backgroundColor;
  frame.style.background = name === "flip" ? `color-mix(in srgb, ${surface} 50%, black)` : surface;
  const away = { left: "-100%", right: "100%", up: "0, -100%", down: "0, 100%" };
  const from = { left: "100%", right: "-100%", up: "0, 100%", down: "0, -100%" };
  const shift = (v) => (v.includes(",") ? `translate(${v})` : `translateX(${v})`);
  const timing = { duration: ms, easing: "ease-in-out" };
  let done;
  const under = () => {
    old.style.zIndex = "0";
    card.style.zIndex = "1";
  };
  const over = () => {
    old.style.zIndex = "2";
  };
  switch (name) {
    case "dissolve":
      over();
      done = old.animate([{ opacity: 1 }, { opacity: 0 }], timing);
      break;
    case "wipe": {
      over();
      const ends = { left: "inset(0 100% 0 0)", right: "inset(0 0 0 100%)", up: "inset(0 0 100% 0)", down: "inset(100% 0 0 0)" };
      done = old.animate([{ clipPath: "inset(0 0 0 0)" }, { clipPath: ends[way] ?? ends.left }], timing);
      break;
    }
    case "scroll":
      under();
      done = card.animate([{ transform: shift(from[way] ?? from.left) }, { transform: "none" }], timing);
      break;
    case "push":
      under();
      old.animate([{ transform: "none" }, { transform: shift(away[way] ?? away.left) }], timing);
      done = card.animate([{ transform: shift(from[way] ?? from.left) }, { transform: "none" }], timing);
      break;
    case "barn door":
      if (way === "close") {
        over();
        done = old.animate([{ clipPath: "inset(0 0 0 0)" }, { clipPath: "inset(0 50% 0 50%)" }], timing);
      } else {
        under();
        done = card.animate([{ clipPath: "inset(0 50% 0 50%)" }, { clipPath: "inset(0 0 0 0)" }], timing);
      }
      break;
    case "iris":
      if (way === "close") {
        over();
        done = old.animate([{ clipPath: "circle(75% at 50% 50%)" }, { clipPath: "circle(0% at 50% 50%)" }], timing);
      } else {
        under();
        done = card.animate([{ clipPath: "circle(0% at 50% 50%)" }, { clipPath: "circle(75% at 50% 50%)" }], timing);
      }
      break;
    case "reveal":
      // The old card slides away, uncovering the new one (VFX-7).
      over();
      done = old.animate([{ transform: "none" }, { transform: shift(away[way] ?? away.left) }], timing);
      break;
    case "shrink":
      // The old card shrinks to its top, center, or bottom (VFX-7).
      over();
      old.style.transformOrigin = way === "center" ? "50% 50%" : `50% ${way === "bottom" ? "100%" : "0"}`;
      done = old.animate([{ transform: "scaleY(1)" }, { transform: "scaleY(0)" }], timing);
      break;
    case "stretch":
      // The new card grows from its top, center, or bottom (VFX-7).
      under();
      card.style.transformOrigin = way === "center" ? "50% 50%" : `50% ${way === "bottom" ? "100%" : "0"}`;
      done = card.animate([{ transform: "scaleY(0)" }, { transform: "scaleY(1)" }], timing);
      done.finished.then(() => (card.style.transformOrigin = ""), () => {});
      break;
    case "venetian": {
      // The new card opens in strips, like blinds (VFX-8).
      under();
      const open = (shown) => ({ clipPath: clipCells(1, 10, () => shown) });
      done = card.animate([open(0), open(1)], timing);
      break;
    }
    case "checkerboard": {
      // Every second square of the new card opens, then the rest (VFX-8).
      under();
      const rows = Math.max(1, Math.round((8 * card.offsetHeight) / (card.offsetWidth || 1)));
      const open = (first, second) => ({ clipPath: clipCells(8, rows, (c, r) => ((c + r) % 2 ? second : first)) });
      done = card.animate([open(0, 0), open(1, 0), open(1, 1)], timing);
      break;
    }
    case "curl":
      over();
      done = curlPage(old, card, way, timing);
      break;
    case "flip": {
      // The old card turns to its edge, then the new one from its edge.
      under();
      const turn = way === "right" ? 90 : -90;
      const at = (angle) => ({ transform: `perspective(${3 * card.offsetWidth}px) rotateY(${angle}deg)` });
      old.animate([{ ...at(0), easing: "ease-in" }, at(turn), at(turn)], { duration: ms, fill: "forwards" });
      done = card.animate([at(-turn), { ...at(-turn), easing: "ease-out" }, at(0)], { duration: ms });
      break;
    }
    case "zoom":
      if (way === "close") {
        over();
        done = old.animate([{ transform: "scale(1)" }, { transform: "scale(0)" }], timing);
      } else {
        under();
        done = card.animate([{ transform: "scale(0)" }, { transform: "scale(1)" }], timing);
      }
      break;
    default:
      old.remove();
      restore();
      return;
  }
  const finish = () => {
    old.remove();
    restore();
  };
  return done.finished.finally(finish);
}

/**
 * A clip-path showing a grid of cells, each open from its top by `shown(col,
 * row)`, from 0 to 1 (VFX-8). It is one polygon that goes from the corner to
 * each cell, around it, and back the same way, so the paths between cells
 * cover nothing. The number of points never changes, so it can be animated.
 */
export function clipCells(cols, rows, shown) {
  const points = ["0% 0%"];
  const at = (x, y) => points.push(`${+((100 * x) / cols).toFixed(3)}% ${+((100 * y) / rows).toFixed(3)}%`);
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      const bottom = r + shown(c, r);
      at(c, r);
      at(c + 1, r);
      at(c + 1, bottom);
      at(c, bottom);
      at(c, r);
      at(0, 0);
    }
  }
  return `polygon(${points.join(", ")})`;
}

/**
 * The page curl (VFX-9), like turning a page of a book: `left` turns the old
 * card over from its bottom right corner, off the new one; `right` turns the
 * new card back over the old, the same thing backwards. `up` and `down` are
 * the same on a pad that turns at the top.
 *
 * A straight fold crosses the page. `flat` is the page on the near side of
 * it; `flap` is the part beyond, mirrored over the fold, so it shows as the
 * back of the paper. Everything moves in a straight line with the fold, so
 * two keyframes are enough. `n` points across the fold, toward the corner;
 * the fold is `d` pixels along it from the top left corner.
 */
function curlPage(old, card, way, timing) {
  const back = way === "right" || way === "down";
  const w = card.offsetWidth;
  const h = card.offsetHeight;
  const wrap = document.createElement("div");
  Object.assign(wrap.style, {
    position: "absolute", left: `${card.offsetLeft}px`, top: `${card.offsetTop}px`, width: `${w}px`, height: `${h}px`,
    overflow: "hidden", pointerEvents: "none", zIndex: "3",
  });
  wrap.className = "xt-curl";
  old.after(wrap);
  const copy = (from) => {
    const page = from.cloneNode(true);
    for (const el of [page, ...page.querySelectorAll("[data-ref]")]) el.removeAttribute("data-ref");
    Object.assign(page.style, { position: "absolute", left: "0", top: "0", margin: "0", overflow: "hidden", zIndex: "auto", transformOrigin: "0 0" });
    return page;
  };
  const page = back ? card : old;
  const flat = copy(page);
  const flap = copy(page);
  // The old card itself gives way to the copies of it.
  if (!back) old.style.visibility = "hidden";
  const [nx, ny] = way === "up" || way === "down" ? [0.28, 0.96] : [0.96, 0.28];
  const end = w * nx + h * ny;
  const far = 2 * (w + h);
  // The half of the plane on one side of the fold: -1 the near, 1 beyond.
  const half = (d, side) => {
    const p = (along, across) => `${(d + across) * nx - along * ny}px ${(d + across) * ny + along * nx}px`;
    return `polygon(${[p(far, 0), p(-far, 0), p(-far, side * far), p(far, side * far)].join(", ")})`;
  };
  const mirror = `matrix(${1 - 2 * nx * nx}, ${-2 * nx * ny}, ${-2 * nx * ny}, ${1 - 2 * ny * ny}, 0, 0)`;
  // The paper's back, with the picture showing through a little, and the
  // light and shade of the bend beside the fold.
  const paper = document.createElement("div");
  Object.assign(paper.style, { position: "absolute", inset: "0", zIndex: "100000", background: "rgba(244, 243, 238, 0.86)" });
  const bend = document.createElement("div");
  Object.assign(bend.style, {
    position: "absolute", left: "0", top: `${-far}px`, width: `${far}px`, height: `${2 * far}px`, zIndex: "100001",
    transformOrigin: `0 ${far}px`,
    background: "linear-gradient(90deg, rgba(0,0,0,0.38), rgba(0,0,0,0.1) 14px, rgba(255,255,255,0.6) 34px, rgba(0,0,0,0.12) 80px, rgba(0,0,0,0) 160px)",
  });
  flap.append(paper, bend);
  // The shadow goes on a box around the flap, as clipping would cut it off.
  const lifted = document.createElement("div");
  Object.assign(lifted.style, { position: "absolute", inset: "0", filter: "drop-shadow(0 0 14px rgba(0, 0, 0, 0.55))" });
  lifted.append(flap);
  wrap.append(flat, lifted);
  const turn = { ...timing, duration: timing.duration * 1.5, direction: back ? "reverse" : "normal", fill: "both" };
  const angle = Math.atan2(ny, nx);
  const move = (el, frame) => el.animate([frame(end), frame(0)], turn);
  move(flap, (d) => ({ clipPath: half(d, 1), transform: `translate(${2 * d * nx}px, ${2 * d * ny}px) ${mirror}` }));
  move(bend, (d) => ({ transform: `translate(${d * nx}px, ${d * ny}px) rotate(${angle}rad)` }));
  const done = move(flat, (d) => ({ clipPath: half(d, -1) }));
  const finish = () => wrap.remove();
  done.finished.then(finish, finish);
  return done;
}

/**
 * How a run of styled text looks (STY-8): the CSS for its font, size,
 * styles, colors (already #RRGGBB from the engine), and shift.
 */
export function runCss(style) {
  const css = {};
  if (style.textfont) css.fontFamily = fontStack(style.textfont);
  const size = Number(style.textsize);
  if (size > 0) css.fontSize = scaledPx(size);
  const on = new Set(String(style.textstyle ?? "").toLowerCase().split(",").filter(Boolean));
  if (on.has("bold")) css.fontWeight = "bold";
  if (on.has("italic")) css.fontStyle = "italic";
  const lines = [];
  // A link's underline and color come from its card (STY-10), by CSS.
  if (on.has("underline")) lines.push("underline");
  if (on.has("strikeout")) lines.push("line-through");
  if (lines.length) css.textDecoration = lines.join(" ");
  if (on.has("box")) css.boxShadow = "inset 0 0 0 1px currentColor";
  if (on.has("threedbox")) css.border = "2px outset";
  if (on.has("condensed")) css.letterSpacing = "-0.05em";
  if (on.has("expanded")) css.letterSpacing = "0.12em";
  if (style.forecolor) css.color = style.forecolor;
  if (style.backcolor) css.backgroundColor = style.backcolor;
  const shift = Number(style.textshift);
  // A positive shift lowers the text, a negative one raises it.
  if (shift) css.verticalAlign = `${-shift}px`;
  return css;
}

/**
 * How a line with settings of its own looks (PAR-5): its indents, which may
 * be negative, and the space above and below it, which adds up between two
 * lines (as OXT-Beyond gives it: 10 below and 6 above leave 16).
 */
export function lineCss(settings, before = {}) {
  const css = {};
  for (const [key, name] of [
    ["firstindent", "textIndent"],
    ["leftindent", "marginLeft"],
    ["rightindent", "marginRight"],
    ["spaceabove", "paddingTop"],
    ["spacebelow", "paddingBottom"],
  ]) {
    const pixels = Number(settings[key]);
    if (pixels) css[name] = `${pixels}px`;
  }
  return { ...css, ...listCss(settings), ...lineLook(settings, before) };
}

/**
 * PAR-12: a line's own alignment, wrapping, border, colors, and padding, as
 * OXT-Beyond draws them: the border and the color start at the line's
 * indents and leave out the space above and below it, which are margins
 * then. Margins that meet give the larger, not both, so this line's adds
 * the space below the line `before`. A line's first tab stop spaces all its
 * tabs, as an unlocked field's does.
 */
function lineLook(settings, before) {
  const css = {};
  const boxed = (s) => Number(s.borderwidth) > 0 || Number(s.padding) > 0 || !!s.bgcolor;
  if (settings.textalign) css.textAlign = settings.textalign;
  if (settings.dontwrap !== undefined) css.whiteSpace = isTrue(settings.dontwrap) ? "pre" : "pre-wrap";
  const stop = tabStops(settings.tabstops)[0];
  if (stop) css.tabSize = `${stop}px`;
  if (boxed(settings)) {
    const above = (Number(settings.spaceabove) || 0) + (boxed(before) ? Number(before.spacebelow) || 0 : 0);
    const width = Number(settings.borderwidth) || 0;
    Object.assign(css, {
      marginTop: `${above}px`,
      marginBottom: `${Number(settings.spacebelow) || 0}px`,
      padding: `${Number(settings.padding) || 0}px`,
      border: width ? `${width}px solid ${settings.bordercolor || "currentColor"}` : "none",
      backgroundColor: settings.bgcolor ?? "",
    });
  }
  if (isTrue(settings.hidden)) css.display = "none";
  return css;
}

/**
 * How a line of a list looks (PAR-9): its text stands a level in for each
 * depth, 24 pixels or its listIndent, and its marker a level before it,
 * drawn by the page, so it is no part of the text. The line's firstIndent
 * has no place in a list.
 */
export const LIST_INDENT = 24;

export function listCss(settings) {
  if (settings.marker === undefined) return {};
  const indent = Number(settings.listindent ?? LIST_INDENT) || 0;
  const left = (Number(settings.leftindent) || 0) + indent * (Number(settings.listdepth) || 1);
  return { textIndent: `${-indent}px`, marginLeft: `${left}px` };
}

/** Give a line's block its marker, as wide as the level it stands in. */
function markLine(block, mark) {
  if (mark === undefined) return;
  block.dataset.marker = mark;
  block.style.setProperty("--xt-marker", block.style.textIndent.replace("-", "") || "0px");
}

/** Cut runs into lines, each run with the return that ends its line. */
function linesOf(runs) {
  const lines = [[]];
  for (const run of runs) {
    for (const text of run.text.split(/(?<=\n)/)) {
      if (text) lines.at(-1).push({ ...run, text });
      if (text.endsWith("\n")) lines.push([]);
    }
  }
  return lines;
}

/**
 * Fill an editable block with a styled field's runs (STY-8), and give it a
 * textarea's `value`, `selectionStart`, `selectionEnd`,
 * `setSelectionRange`, `readOnly`, and `disabled`, so the field code works
 * on it unchanged. Its text is plain text nodes in spans (white-space:
 * pre-wrap keeps line breaks), so `value` is its textContent; nothing from
 * the stack is ever read as HTML.
 *
 * With `lineCss` (PAR-5), each line is a block of its own that holds its
 * return too, so the text is the same; a block shows no empty line for the
 * return at its end.
 */
function styledField(doc, el, runs, lineCss = null, lineMark = null) {
  el.classList.add("xt-styled");
  el.setAttribute("role", "textbox");
  el.setAttribute("aria-multiline", "true");
  el.tabIndex = 0;
  const addRun = (parent, run) => {
    const span = doc.createElement("span");
    span.textContent = run.text;
    Object.assign(span.style, run.css);
    if (run.link !== null && run.link !== undefined) {
      span.dataset.link = run.link;
      // STY-10: drawn in the visited color once clicked.
      if (visitedLinks.has(`${el.dataset.ref}\n${run.link}`)) span.classList.add("xt-visited");
    }
    parent.append(span);
  };
  if (lineCss) {
    for (const [i, line] of linesOf(runs).entries()) {
      const block = doc.createElement("div");
      block.className = "xt-line";
      Object.assign(block.style, lineCss(i + 1));
      markLine(block, lineMark?.(i + 1));
      for (const run of line) addRun(block, run);
      // The caret needs a place in an empty last line, and the line a height.
      if (!line.length) block.append(doc.createTextNode(""), doc.createElement("br"));
      el.append(block);
    }
  } else {
    for (const run of runs) addRun(el, run);
    // A last empty line shows only with something after it.
    if (runs.at(-1)?.text.endsWith("\n")) el.append(doc.createElement("br"));
  }
  const texts = () => {
    const walker = doc.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    const out = [];
    while (walker.nextNode()) out.push(walker.currentNode);
    return out;
  };
  // A DOM position as an offset in the text, in UTF-16 units as a
  // textarea counts.
  const offsetOf = (node, offset) => {
    if (!el.contains(node)) return null;
    let at = 0;
    if (node.nodeType !== 3) {
      const before = [...node.childNodes].slice(0, offset);
      for (const n of texts()) {
        if (before.some((b) => b === n || b.contains(n))) at += n.data.length;
        else if (node.contains(n) || !el.contains(n)) continue;
        else if (n.compareDocumentPosition(node) & Node.DOCUMENT_POSITION_FOLLOWING) at += n.data.length;
      }
      return at;
    }
    for (const n of texts()) {
      if (n === node) return at + offset;
      at += n.data.length;
    }
    return at;
  };
  const positionOf = (offset) => {
    let left = offset;
    const all = texts();
    for (const [i, n] of all.entries()) {
      // After a line's return is the next line's block, not the end of its own.
      const nextLine = lineCss && left === n.data.length && n.data.endsWith("\n") && i + 1 < all.length;
      if (left <= n.data.length && !nextLine) return [n, left];
      left -= n.data.length;
    }
    const last = all.at(-1);
    return last ? [last, last.data.length] : [el, 0];
  };
  const range = () => {
    const sel = doc.getSelection?.();
    if (!sel || !sel.rangeCount) return null;
    const r = sel.getRangeAt(0);
    const a = offsetOf(r.startContainer, r.startOffset);
    const b = offsetOf(r.endContainer, r.endOffset);
    return a === null || b === null ? null : [a, b];
  };
  let disabled = false;
  Object.defineProperties(el, {
    value: {
      get: () => el.textContent,
      set: (v) => {
        el.textContent = v;
      },
    },
    selectionStart: { get: () => range()?.[0] ?? 0 },
    selectionEnd: { get: () => range()?.[1] ?? 0 },
    readOnly: {
      get: () => el.contentEditable !== "true",
      set: (v) => {
        el.contentEditable = v || disabled ? "false" : "true";
      },
    },
    disabled: {
      get: () => disabled,
      set: (v) => {
        disabled = Boolean(v);
        el.setAttribute("aria-disabled", String(disabled));
        if (disabled) el.contentEditable = "false";
      },
    },
  });
  el.setSelectionRange = (a, b) => {
    const sel = doc.getSelection?.();
    if (!sel) return;
    const r = doc.createRange();
    r.setStart(...positionOf(a));
    r.setEnd(...positionOf(b));
    sel.removeAllRanges();
    sel.addRange(r);
  };
  // Typing goes into the text node at the caret, so the new text takes
  // the style it is typed into, as the engine also says (STY-2).
  el.insertTyped = (typed) => {
    const [a, b] = range() ?? [el.textContent.length, el.textContent.length];
    const r = doc.createRange();
    r.setStart(...positionOf(a));
    r.setEnd(...positionOf(b));
    r.deleteContents();
    const [node, at] = positionOf(a);
    if (node.nodeType === 3) node.insertData(at, typed);
    else el.append(doc.createTextNode(typed));
    el.setSelectionRange(a + typed.length, a + typed.length);
  };
  // No rich text comes in: pasting and dropping give plain text, and the
  // browser's own bold and italic shortcuts do nothing.
  el.addEventListener("beforeinput", (e) => {
    if (e.inputType.startsWith("format") || e.inputType === "insertFromDrop") e.preventDefault();
    // PAR-5: a deletion that takes a return joins two lines' blocks, which a
    // browser does its own way, keeping the return; so it is done here. The
    // field is drawn again afterwards, with the settings the engine gives
    // the joined line (PAR-3).
    if (!lineCss || el.readOnly || !e.inputType.startsWith("delete")) return;
    let [a, b] = range() ?? [0, 0];
    if (a === b) {
      const target = e.getTargetRanges?.()[0];
      if (target) {
        a = offsetOf(target.startContainer, target.startOffset) ?? a;
        b = offsetOf(target.endContainer, target.endOffset) ?? b;
      }
      if (a === b) {
        if (e.inputType.endsWith("Forward")) b += 1;
        else a = Math.max(0, a - 1);
      }
    }
    if (!el.textContent.slice(a, b).includes("\n")) return;
    e.preventDefault();
    el.setSelectionRange(a, b);
    el.insertTyped("");
    el.dispatchEvent(new Event("input"));
  });
  el.addEventListener("paste", (e) => {
    e.preventDefault();
    if (el.readOnly) return;
    el.insertTyped(e.clipboardData?.getData("text/plain") ?? "");
    el.dispatchEvent(new Event("input"));
  });
}

/**
 * A graphic's points (GRC-2): `x,y` lines in card coordinates, made
 * relative to its top left; an empty line starts a new piece.
 */
export function parsePoints(text, left, top) {
  const pieces = [[]];
  for (const line of String(text ?? "").split("\n")) {
    const m = /^\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*$/.exec(line);
    if (m) pieces.at(-1).push([Number(m[1]) - left, Number(m[2]) - top]);
    else if (pieces.at(-1).length) pieces.push([]);
  }
  return pieces.filter((p) => p.length);
}

/**
 * The SVG path of a graphic's shape (GRC-1): a line or polygon joins its
 * points (a polygon closes itself back to its first point); a curve passes
 * smoothly through them (Catmull-Rom, as Bezier segments); a regular
 * polygon has its corners inside the box, the first at 3 o'clock turned
 * clockwise by its angle; part of an oval is an arc or a wedge (GRC-10).
 */
export function shapePath(shape) {
  const f = (n) => Math.round(n * 100) / 100;
  if (shape.style === "arc") {
    // Angles go counterclockwise from 3 o'clock, as LiveCode's do; the
    // screen's y goes down, so up is minus.
    const { width, height } = shape.box;
    const half = shape.width / 2;
    const [cx, cy] = [width / 2, height / 2];
    const rx = Math.max(0, width / 2 - half);
    const ry = Math.max(0, height / 2 - half);
    const at = (deg) => [cx + rx * Math.cos((deg * Math.PI) / 180), cy - ry * Math.sin((deg * Math.PI) / 180)];
    const [x0, y0] = at(shape.start);
    const [x1, y1] = at(shape.start + shape.arc);
    // Sweep 0 is counterclockwise on the screen.
    const curve = `A${f(rx)},${f(ry)} 0 ${shape.arc > 180 ? 1 : 0} 0 ${f(x1)},${f(y1)}`;
    return shape.fill ? `M${f(cx)},${f(cy)}L${f(x0)},${f(y0)}${curve}Z` : `M${f(x0)},${f(y0)}${curve}`;
  }
  if (shape.style === "box" || shape.style === "oval") {
    // GRC-31: the line inside the rect, clockwise from the top left.
    const { width, height } = shape.box;
    const half = shape.width / 2;
    const [l, t, r, b] = [half, half, Math.max(half, width - half), Math.max(half, height - half)];
    if (shape.style === "oval") {
      const [rx, ry, y] = [(r - l) / 2, (b - t) / 2, (t + b) / 2];
      return `M${f(r)},${f(y)}A${f(rx)},${f(ry)} 0 1 0 ${f(l)},${f(y)}A${f(rx)},${f(ry)} 0 1 0 ${f(r)},${f(y)}Z`;
    }
    const c = Math.min(Math.max(0, shape.radius - half), (r - l) / 2, (b - t) / 2);
    if (!c) return `M${f(l)},${f(t)}H${f(r)}V${f(b)}H${f(l)}Z`;
    const turn = (x, y) => `A${f(c)},${f(c)} 0 0 1 ${f(x)},${f(y)}`;
    return `M${f(l + c)},${f(t)}H${f(r - c)}${turn(r, t + c)}V${f(b - c)}${turn(r - c, b)}H${f(l + c)}${turn(l, b - c)}V${f(t + c)}${turn(l + c, t)}Z`;
  }
  if (shape.style === "regular") {
    const { width, height } = shape.box;
    const half = shape.width / 2;
    const cx = width / 2;
    const cy = height / 2;
    const rx = Math.max(0, width / 2 - half);
    const ry = Math.max(0, height / 2 - half);
    const corners = [];
    // The first corner at 3 o'clock, the others clockwise, all turned
    // clockwise by the angle (GRC-10), as in LiveCode.
    const turn = ((shape.angle || 0) * Math.PI) / 180;
    for (let i = 0; i < shape.sides; i++) {
      const a = turn + (2 * Math.PI * i) / shape.sides;
      corners.push(`${f(cx + rx * Math.cos(a))},${f(cy + ry * Math.sin(a))}`);
    }
    return `M${corners.join("L")}Z`;
  }
  return shape.pieces
    .map((pts) => {
      if (shape.style === "curve" && pts.length > 2) {
        let d = `M${f(pts[0][0])},${f(pts[0][1])}`;
        for (let i = 0; i < pts.length - 1; i++) {
          const p0 = pts[Math.max(0, i - 1)];
          const [p1, p2] = [pts[i], pts[i + 1]];
          const p3 = pts[Math.min(pts.length - 1, i + 2)];
          const c1 = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
          const c2 = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
          d += `C${f(c1[0])},${f(c1[1])} ${f(c2[0])},${f(c2[1])} ${f(p2[0])},${f(p2[1])}`;
        }
        return d;
      }
      const d = `M${pts.map(([x, y]) => `${f(x)},${f(y)}`).join("L")}`;
      return shape.style === "polygon" && pts.length > 2 ? `${d}Z` : d;
    })
    .join("");
}

/** How a graphic's lines are dashed, end, and meet (GRC-31). */
function lineStyle(path, shape) {
  path.setAttribute("stroke-linejoin", shape.join ?? "round");
  path.setAttribute("stroke-linecap", shape.cap ?? "round");
  if (shape.join === "miter") path.setAttribute("stroke-miterlimit", String(shape.miter || 10));
  if (shape.dashes) path.setAttribute("stroke-dasharray", shape.dashes);
}

/** Draw a graphic's shape as SVG (GRC-1). */
function buildShape(doc, el, shape) {
  const NS = "http://www.w3.org/2000/svg";
  const svg = doc.createElementNS(NS, "svg");
  if (shape.jagged) svg.setAttribute("shape-rendering", "crispEdges");
  // GRD-5: gradients as patterns of their pictures, laid over the
  // graphic's box (a path's own numbers, or the box from 0,0).
  if (shape.gradientUrls) {
    const defs = doc.createElementNS(NS, "defs");
    const [x, y, w, h] = shape.style === "path" ? shape.viewBox : [0, 0, shape.box.width, shape.box.height];
    const pattern = (url) => {
      const id = `xt-gradient-${++gradientPatterns}`;
      const p = doc.createElementNS(NS, "pattern");
      p.setAttribute("id", id);
      p.setAttribute("patternUnits", "userSpaceOnUse");
      for (const [k, v] of Object.entries({ x, y, width: w, height: h })) p.setAttribute(k, String(v));
      const image = doc.createElementNS(NS, "image");
      image.setAttribute("href", url);
      for (const [k, v] of Object.entries({ x, y, width: w, height: h })) image.setAttribute(k, String(v));
      image.setAttribute("preserveAspectRatio", "none");
      p.append(image);
      defs.append(p);
      return `url(#${id})`;
    };
    shape = { ...shape };
    if (shape.gradientUrls.fill) shape.fill = pattern(shape.gradientUrls.fill);
    if (shape.gradientUrls.stroke) shape.stroke = pattern(shape.gradientUrls.stroke);
    svg.append(defs);
  }
  // PAT-3: patterns, from the graphic's top left corner. A path's are in
  // its own numbers, which its box stretches.
  if (shape.tiles) {
    const defs = doc.createElementNS(NS, "defs");
    const [x, y, w, h] = shape.style === "path" ? shape.viewBox : [0, 0, shape.box.width, shape.box.height];
    const [sx, sy] = [w / (shape.box.width || 1) || 1, h / (shape.box.height || 1) || 1];
    const inset = shape.inset ?? 0;
    const pattern = (tile) => {
      const p = doc.createElementNS(NS, "pattern");
      const image = doc.createElementNS(NS, "image");
      const size = { width: Number(tile.width) * sx, height: Number(tile.height) * sy };
      p.setAttribute("id", `xt-pattern-${++gradientPatterns}`);
      p.setAttribute("patternUnits", "userSpaceOnUse");
      for (const [k, v] of Object.entries({ x: x - inset * sx, y: y - inset * sy, ...size })) p.setAttribute(k, String(v));
      for (const [k, v] of Object.entries(size)) image.setAttribute(k, String(v));
      image.setAttribute("href", tile.src);
      image.setAttribute("preserveAspectRatio", "none");
      p.append(image);
      defs.append(p);
      return `url(#${p.getAttribute("id")})`;
    };
    const { fill, stroke } = shape.tiles;
    shape = { ...shape };
    if (fill && !shape.gradientUrls?.fill) shape.fill = pattern(fill);
    if (stroke && shape.width > 0 && !shape.gradientUrls?.stroke) shape.stroke = pattern(stroke);
    svg.append(defs);
  }
  svg.setAttribute("class", "xt-shape");
  svg.setAttribute("width", String(shape.box.width));
  svg.setAttribute("height", String(shape.box.height));
  svg.setAttribute("aria-hidden", "true");
  const path = doc.createElementNS(NS, "path");
  if (shape.style === "path") {
    // GRC-3: stretched to fill, as an SVG viewBox does; the line keeps its
    // width in pixels (GRC-5).
    svg.setAttribute("viewBox", shape.viewBox.join(" "));
    svg.setAttribute("preserveAspectRatio", shape.keepRatio ? "xMidYMid meet" : "none");
    svg.style.left = `${shape.inset ?? 0}px`;
    svg.style.top = `${shape.inset ?? 0}px`;
    path.setAttribute("d", shape.path);
    // SVG applies the last of these first: the flip, then the turn.
    const turn = [shape.angle ? `rotate(${shape.angle})` : "", shape.flipped ? "scale(1,-1)" : ""].filter(Boolean).join(" ");
    if (turn) path.setAttribute("transform", turn);
    path.setAttribute("vector-effect", "non-scaling-stroke");
    path.setAttribute("stroke", shape.stroke);
    path.setAttribute("stroke-width", String(shape.width));
    lineStyle(path, shape);
    path.setAttribute("fill", shape.fill || "none");
    path.setAttribute("fill-rule", shape.fillRule);
    svg.append(path);
    el.append(svg);
    return;
  }
  path.setAttribute("d", shapePath(shape));
  path.setAttribute("stroke", shape.stroke);
  path.setAttribute("stroke-width", String(shape.width));
  lineStyle(path, shape);
  // Only closed shapes fill; a line or a curve is only its stroke. An
  // arc with a fill is a wedge, closed through the middle.
  const closed = ["polygon", "regular", "arc", "box", "oval"].includes(shape.style);
  path.setAttribute("fill", closed && shape.fill ? shape.fill : "none");
  if ((shape.startArrow || shape.endArrow) && shape.width > 0) {
    const defs = doc.createElementNS(NS, "defs");
    const marker = doc.createElementNS(NS, "marker");
    const id = `xt-arrow-${Math.random().toString(36).slice(2)}`;
    const { tip, back } = arrowhead(shape.width, shape.arrowSize);
    marker.setAttribute("id", id);
    // In pixels: by default a marker grows with the line's width as well.
    marker.setAttribute("markerUnits", "userSpaceOnUse");
    marker.setAttribute("viewBox", `${-tip} ${-tip} ${2 * tip} ${2 * tip}`);
    marker.setAttribute("refX", "0");
    marker.setAttribute("refY", "0");
    marker.setAttribute("markerWidth", String(2 * tip));
    marker.setAttribute("markerHeight", String(2 * tip));
    marker.setAttribute("orient", "auto-start-reverse");
    const head = doc.createElementNS(NS, "path");
    head.setAttribute("d", `M${-back},${-back}L${tip},0L${-back},${back}Z`);
    head.setAttribute("fill", shape.stroke);
    marker.append(head);
    defs.append(marker);
    svg.append(defs);
    if (shape.startArrow) path.setAttribute("marker-start", `url(#${id})`);
    if (shape.endArrow) path.setAttribute("marker-end", `url(#${id})`);
  }
  svg.append(path);
  for (const [x, y] of shape.marker ? shape.pieces.flat() : []) {
    const marker = doc.createElementNS(NS, "path");
    marker.setAttribute("class", "xt-marker");
    marker.setAttribute("d", shape.marker.path);
    marker.setAttribute("transform", `translate(${f2(x)},${f2(y)})`);
    marker.setAttribute("fill", shape.marker.fill);
    marker.setAttribute("stroke", shape.marker.stroke);
    marker.setAttribute("stroke-width", String(shape.marker.width));
    svg.append(marker);
  }
  el.append(svg);
}

/**
 * An arrowhead's size in pixels, as OpenXTalk draws one (GRC-17, measured in
 * OXT-Beyond 9.7.1): how far its tip is past the line's last point, and how
 * far its two back corners are behind the point and to each side of it.
 */
export function arrowhead(lineSize, arrowSize) {
  const tip = Math.floor(arrowSize + 2 + lineSize * (1 + arrowSize / 8));
  return { tip, back: Math.floor(tip * Math.SQRT1_2) };
}

/** At most two decimals. */
const f2 = (n) => Math.round(n * 100) / 100;

let gradientPatterns = 0;

/** The field the engine says is selected, from the view's windows. */
function selectedField(view) {
  const seek = (parts) => {
    for (const p of parts ? Object.values(parts) : []) {
      if (p.selection !== undefined) return p;
      const inner = seek(p.parts);
      if (inner) return inner;
    }
    return null;
  };
  for (const w of view?.windows ? Object.values(view.windows) : []) {
    const found = seek(w.parts);
    if (found) return found;
  }
  return null;
}

/** The menu button the left button went down on: its reference and element. */
let pressedMenu = null;
/** The locked field the left button went down on, by reference. */
let pressedField = null;
/** EVT-22: the part a press began on, and the one just released. */
let pressedButton = null;
let releasedButton = null;

/**
 * EVT-22 (2026-12-22): a release sends the part's click (`act`, its
 * mouseUp) when the press began on that part, found by reference: a hover
 * border or another redraw between press and release replaces the
 * element, and Safari then sends no "click" (Chrome and Firefox are more
 * forgiving). The "click" that may follow is skipped; one with no press
 * (the keyboard) still clicks.
 */
function clickOnRelease(el, ref, act) {
  el.dataset.upOnRelease = "true";
  const mine = (e) => e.target.closest?.("[data-ref]") === el;
  el.addEventListener("pointerdown", (e) => {
    if (e.button === 0 && mine(e)) pressedButton = ref;
  });
  el.addEventListener("pointerup", (e) => {
    if (e.button !== 0 || !mine(e)) return;
    const pressed = pressedButton === ref;
    pressedButton = null;
    if (!pressed) return;
    releasedButton = ref;
    setTimeout(() => {
      if (releasedButton === ref) releasedButton = null;
    }, 0);
    act();
  });
  el.addEventListener("click", (e) => {
    if (!mine(e)) return;
    if (releasedButton === ref) return void (releasedButton = null);
    act();
  });
}
// The list field pressed (LFD-4), its line, and whether it took the press.
let pressedList = null;
// The cell being edited in an unlocked table (TBL-9): `{ ref, row,
// column }`. Kept here because the field is drawn again after the engine
// runs, and the editor must open again on the same cell.
let editingCell = null;
/** The links clicked so far, as "field ref\nlink text" (STY-10). */
const visitedLinks = new Set();

/** The link pressed in a locked field (STY-8), until the release. */
let pressedLink = null;

/**
 * How far each field is scrolled, by reference (SCL-2): kept here, because a
 * redraw replaces the element. `set` is the script's last scroll done.
 */
const fieldScrolls = new Map();

/** A new engine's fields start at their tops. */
export function forgetScrolls() {
  fieldScrolls.clear();
}

/** Scroll a newly drawn field to where it was, or where a script wants it. */
function placeScroll(el, events) {
  const ref = el.dataset.ref;
  const at = fieldScrolls.get(ref) ?? { left: 0, top: 0, set: undefined };
  const asked = el.xtScroll !== at.set;
  if (asked) {
    const [left, top] = String(el.xtScroll ?? "0,0").split(",").map(Number);
    Object.assign(at, { left, top, set: el.xtScroll });
  }
  if (!asked && !at.left && !at.top) return;
  el.scrollLeft = at.left;
  el.scrollTop = at.top;
  // No further than the text goes: the engine hears where it stopped.
  Object.assign(at, { left: Math.round(el.scrollLeft), top: Math.round(el.scrollTop) });
  fieldScrolls.set(ref, at);
  if (asked) tellScroll(el, at.left, at.top, events);
}

/** Tell the engine where it is scrolled to. The way a group scrolls freely
 *  (GRP-9), the browser stays at 0, and the engine's own number holds. */
function tellScroll(el, left, top, events) {
  events.scrolled?.(el.dataset.ref, el.xtFree?.x ?? left, el.xtFree?.y ?? top);
}

/** Fields whose `scrollbarDrag` is still running, so they never pile up. */
const dragging = new Set();

function fieldScrolled(el, ref, events) {
  const [left, top] = [Math.round(el.scrollLeft), Math.round(el.scrollTop)];
  const at = fieldScrolls.get(ref) ?? { set: el.xtScroll, left: 0, top: 0 };
  if (!el.isConnected || (at.left === left && at.top === top)) return;
  fieldScrolls.set(ref, { ...at, left, top });
  tellScroll(el, left, top, events);
  if (dragging.has(ref)) return;
  dragging.add(ref);
  Promise.resolve(events.send(ref, "scrollbarDrag")).finally(() => dragging.delete(ref));
}

/**
 * How much larger a card is drawn than its own units (WIN-32): page
 * distances over it are divided by this.
 */
function zoomOf(el) {
  return Number(el?.closest?.(".xt-card")?.dataset.scale) || 1;
}

/** Where an event happened, relative to its card's top-left corner. */
function cardPoint(el, e) {
  const card = el.closest(".xt-card");
  const r = card ? card.getBoundingClientRect() : { left: 0, top: 0 };
  // A scrolled window shows the card from another point (WIN-15); a scaled
  // one has more page pixels to a card's (WIN-32).
  const [sx, sy] = (card?.dataset.scroll ?? "0,0").split(",").map(Number);
  const z = zoomOf(card);
  return [Math.round((e.clientX - r.left) / z + sx), Math.round((e.clientY - r.top) / (z * (Number(card?.dataset.stretch) || 1)) + sy)];
}

/**
 * The mouse messages every part and card gets (EVT-1, EVT-2): mouseDown on
 * a press, mouseStillDown every tenth of a second while held (never
 * overlapping), mouseEnter and mouseLeave, and the pointer's place for
 * `the mouseLoc` and `the clickLoc`. mouseUp stays with each part's click.
 */
/**
 * Drag and drop onto a card or part (DRG-2): dragEnter, dragMove,
 * dragLeave, and dragDrop, as LiveCode sends them. During the drag a page
 * may only see what kinds of data are coming (files, text, html), so the
 * data's contents arrive with the drop.
 */
/** What follows the pointer in a drag (DRG-4, DRG-6), not yet on a page. */
function dragGhost(doc, source, text, image) {
  const ghost = doc.createElement("div");
  ghost.className = "xt-drag-ghost";
  const part = doc.querySelector(`[data-ref="${CSS.escape(source)}"]`);
  // DRG-4: the dragImage, if it is shown somewhere to copy it from. An image
  // dragged with neither that nor text shows itself.
  const shown = image && [...doc.querySelectorAll("img.xt-part")].find((i) => i.dataset.ref?.startsWith(`image id ${image} `));
  const picture = shown || (!text && part?.tagName === "IMG" ? part : null);
  if (picture) {
    const copy = picture.cloneNode();
    // Not the part itself: nothing is to find it as that.
    for (const { name } of [...copy.attributes]) if (name.startsWith("data-") || name === "id") copy.removeAttribute(name);
    ghost.classList.add("xt-drag-picture");
    ghost.append(copy);
  } else if (text) ghost.textContent = text.split("\n")[0].slice(0, 40);
  else if (part) {
    // DRG-6: no text and no dragImage, such as a swatch's private data: a
    // small copy of how the part looks, its colors and gradient, follows
    // the pointer instead of an ellipsis.
    const look = doc.defaultView.getComputedStyle(part);
    ghost.classList.add("xt-drag-swatch");
    Object.assign(ghost.style, {
      width: `${Math.min(part.offsetWidth, 48)}px`,
      height: `${Math.min(part.offsetHeight, 32)}px`,
      background: look.background,
      borderRadius: look.borderRadius,
    });
  } else ghost.textContent = "\u2026";
  return ghost;
}

/** The cursors that say what a drop would do (DRG-11). */
const DRAG_CURSORS = { copy: "copy", move: "grabbing", link: "alias", none: "not-allowed" };

/**
 * DRG-10 (maintainer, 2026-12-31): what is dragged belongs to no window. A
 * native app shows it in a small window of its own, over everything. Where
 * there is none, each stack's system window shows its part of it, at the
 * same place on the screen, so it goes on from one to the next.
 */
function dragGhosts(doc, ghost, events) {
  // Every window, and how far its corner is from the pressed one's.
  const windows = events.dragWindows?.(doc) ?? [{ doc, dx: 0, dy: 0 }];
  const app = events.dragImage;
  const shown = windows.map((w) => {
    const el = w.doc === doc ? ghost : w.doc.importNode(ghost, true);
    if (app) el.style.visibility = "hidden";
    w.doc.body.append(el);
    return { ...w, el };
  });
  let css = "";
  let ended = false;
  if (app) {
    ghostPicture(ghost).then(
      (picture) => ended || app("show", picture),
      // One that can't be read, from elsewhere: the windows show it.
      () => shown.forEach(({ el }) => (el.style.visibility = "")),
    );
  }
  return {
    follow(e) {
      for (const { el, dx, dy } of shown) Object.assign(el.style, { left: `${e.clientX + dx + 10}px`, top: `${e.clientY + dy + 10}px` });
      if (app && !ended) app("follow", { cursor: css.startsWith("url(") ? "" : css });
    },
    /** DRG-11: what a drop would do here, unless a script set a cursor. */
    cursor(state) {
      if (ended) return;
      const now = cursorCss(state.cursor) || DRAG_CURSORS[state.accept ? state.action : "none"] || "default";
      if (now === css) return;
      css = now;
      for (const { doc: d } of shown) {
        // Not a class: a window's are the page's, copied at each redraw.
        d.documentElement.dataset.dragCursor = "";
        d.documentElement.style.setProperty("--xt-drag-cursor", css);
      }
      app?.("follow", { cursor: css.startsWith("url(") ? "" : css });
    },
    end() {
      ended = true;
      for (const { doc: d, el } of shown) {
        el.remove();
        delete d.documentElement.dataset.dragCursor;
      }
      app?.("end");
    },
  };
}

/** What follows the pointer as a PNG, for the app's window (DRG-10), and
 *  its size in the page's pixels. */
async function ghostPicture(ghost) {
  const doc = ghost.ownerDocument;
  const view = doc.defaultView;
  const { width, height } = ghost.getBoundingClientRect();
  if (!width || !height) throw new Error("nothing to show");
  const sharp = Math.max(2, view.devicePixelRatio || 1);
  const canvas = doc.createElement("canvas");
  Object.assign(canvas, { width: Math.ceil(width * sharp), height: Math.ceil(height * sharp) });
  const g = canvas.getContext("2d");
  g.scale(sharp, sharp);
  const load = async (src) => {
    const picture = new view.Image();
    picture.src = src;
    await picture.decode();
    return picture;
  };
  const img = ghost.querySelector("img");
  if (img) g.drawImage(await load(img.src), 0, 0, width, height);
  else {
    const look = view.getComputedStyle(ghost);
    const box = new view.Path2D();
    box.roundRect(0.5, 0.5, width - 1, height - 1, Number.parseFloat(look.borderRadius) || 0);
    g.fillStyle = look.backgroundColor;
    g.fill(box);
    // A gradient is a picture in the background (GRD-5), the first in front.
    g.save();
    g.clip(box);
    for (const [, src] of [...look.backgroundImage.matchAll(/url\("([^"]+)"\)/g)].reverse()) g.drawImage(await load(src), 0, 0, width, height);
    g.restore();
    g.strokeStyle = look.borderTopColor;
    g.stroke(box);
    if (ghost.textContent) {
      g.font = look.font;
      g.fillStyle = look.color;
      g.textBaseline = "middle";
      g.fillText(ghost.textContent, Number.parseFloat(look.paddingLeft) + 1, height / 2, width - 10);
    }
  }
  return { png: canvas.toDataURL("image/png").replace(/^.*,/, ""), width, height };
}

/**
 * A drag that starts in a stack (DRG-3): the page follows the pointer
 * itself, as a browser's own drag must have its data before a script could
 * give it. The messages go out one at a time, in order; dragMove only when
 * the one before has finished. It can't leave for another program yet.
 */
function dragFrom(source, text, image, start, events, from) {
  const doc = start.target?.ownerDocument ?? start.view.document;
  const ghosts = dragGhosts(doc, dragGhost(doc, source, text, image), events);
  let over = "";
  let place = null;
  let queue = Promise.resolve();
  let idle = true;
  const then = (job) => (queue = queue.then(job).catch(() => {}));
  const tell = (ref, message) => (events.heard?.(ref, message) === false ? null : events.send(ref, message));
  const under = (e) => {
    const at = events.dropPlace?.(doc, e.clientX, e.clientY) ?? { doc, x: e.clientX, y: e.clientY };
    const el = partAt(at);
    // DRG-8: a stack being edited hears it as its card, as its controls
    // aren't in use; only front scripts get those messages.
    return el ? { el, ref: el.dataset.ref, at: textPlace(el, at.x, at.y) } : null;
  };
  const follow = (e, down = true) => {
    tellPointer(from, e, down, events);
    ghosts.follow(e);
    place = under(e);
    const ref = place?.ref ?? "";
    if (ref !== over) {
      const left = over;
      over = ref;
      then(async () => {
        if (left) await tell(left, "dragLeave");
        events.drag(ref, "over");
        if (ref) await tell(ref, "dragEnter");
        ghosts.cursor(events.drag(ref, "state"));
      });
    } else if (ref && idle) {
      idle = false;
      then(async () => {
        await tell(ref, "dragMove");
        ghosts.cursor(events.drag(ref, "state"));
      }).then(() => (idle = true));
    }
  };
  follow(start);
  return {
    follow,
    /** The button came up, or (`dropped` false) the drag was given up. */
    async end(e, dropped) {
      ghosts.end();
      if (dropped) follow(e, false);
      await queue;
      const to = place;
      if (dropped && to && events.drag(to.ref, "over", to.at === null ? {} : { at: toChars(to.el.value, to.at) }).accept) {
        // Read before the script runs, which may change it.
        const carried = events.drag(to.ref, "state").text;
        const passed = await events.key(to.ref, "dragDrop", []);
        if (passed) dropText(to, carried, events);
      } else events.drag("", "refuse");
      await tell(source, "dragEnd");
      events.drag("", "end");
    },
  };
}

/** Where in an unlocked field's text a point is, or null (DRG-5). */
function textPlace(el, x, y) {
  if (el.tagName !== "TEXTAREA" || el.readOnly) return null;
  const found = el.ownerDocument.caretPositionFromPoint?.(x, y);
  return found?.offsetNode === el ? found.offset : el.selectionEnd;
}

/**
 * The character of a field's text under a point, counted from 0 in
 * characters as the engine counts them (EVT-19), or null off its text.
 */
function charUnder(el, x, y) {
  if (el.tagName !== "TEXTAREA") return null;
  const found = el.ownerDocument.caretPositionFromPoint?.(x, y);
  if (found?.offsetNode !== el) return null;
  return toChars(el.value, found.offset);
}

/** Text dropped on an unlocked field goes in where it landed (DRG-5). */
function dropText({ ref, at, el }, text, events) {
  if (at === null || !text) return;
  const field = [...el.ownerDocument.querySelectorAll("textarea")].find((f) => f.dataset.ref === ref);
  if (!field || field.readOnly || field.disabled) return;
  const start = Math.min(at, field.value.length);
  field.focus();
  replaceRange(field, ref, events, start, start, text);
  choose(field, ref, events, start, start + text.length);
}

function dropMessages(el, ref, events) {
  if (!events.drag) return;
  let accepting = false;
  let lastMove = 0;
  const kinds = (transfer) => {
    const types = [...(transfer?.types ?? [])];
    const data = {};
    if (types.includes("Files")) data.files = "";
    if (types.includes("text/plain")) data.text = "";
    if (types.includes("text/html")) data.html = "";
    return data;
  };
  let action = "copy";
  const decided = () => ({ accept: accepting, action } = events.drag(ref, "state"));
  el.addEventListener("dragenter", (e) => {
    e.stopPropagation();
    if (el.contains(e.relatedTarget)) return; // moving between its own parts
    e.preventDefault();
    accepting = events.drag(ref, "begin", kinds(e.dataTransfer)).accept;
    Promise.resolve(events.send(ref, "dragEnter")).then(decided);
  });
  el.addEventListener("dragover", (e) => {
    e.stopPropagation();
    if (accepting) {
      e.preventDefault();
      // DRG-11: the system shows the action's cursor. One the program
      // dragged from doesn't allow would refuse the drop.
      const { effectAllowed: may } = e.dataTransfer;
      e.dataTransfer.dropEffect = ["all", "uninitialized"].includes(may) || may?.toLowerCase().includes(action) ? action : "copy";
    }
    const now = Date.now();
    if (now - lastMove > 100) {
      lastMove = now;
      Promise.resolve(events.send(ref, "dragMove")).then(decided);
    }
  });
  el.addEventListener("dragleave", (e) => {
    e.stopPropagation();
    if (el.contains(e.relatedTarget)) return;
    events.send(ref, "dragLeave");
  });
  el.addEventListener("drop", async (e) => {
    e.preventDefault();
    e.stopPropagation();
    if (!accepting) return;
    const data = await events.dropData(e.dataTransfer);
    events.drag(ref, "begin", data);
    // DRG-5: a field takes the text itself, unless a handler keeps it.
    const to = { el, ref, at: textPlace(el, e.clientX, e.clientY) };
    if (to.at !== null) events.drag(ref, "over", { at: toChars(el.value, to.at) });
    const passed = await events.key(ref, "dragDrop", []);
    if (passed) dropText(to, data.text, events);
    events.drag(ref, "end");
    accepting = false;
  });
}

/**
 * Where the pointer is on the screen (EVT-4): relative to the screen's
 * top-left corner, the screenRect's origin.
 */
function screenPoint(el, e) {
  const screen = el.closest(".xt-screen") ?? el.ownerDocument.body;
  const r = screen.getBoundingClientRect();
  return { sx: Math.round(e.clientX - r.left), sy: Math.round(e.clientY - r.top) };
}

/**
 * The part or card at a point of a window, looking through what the page
 * itself draws on top, as the handles of what is selected: a drop on them
 * is one on the card (DRG-9).
 */
function partAt({ doc, x, y }) {
  for (const el of doc.elementsFromPoint(x, y)) {
    const part = el.closest("[data-ref]");
    if (part) return part;
  }
  return null;
}

/**
 * Tell the engine where the pointer is, and over what, from an event of the
 * window that was pressed in: a drag or a release may be over another stack,
 * in another system window (DRG-8, EVT-27). Without it `the mouseStack` and
 * `the mouseControl` were empty from a release to the next move.
 */
function tellPointer(el, e, down, events) {
  const doc = el.ownerDocument;
  const at = events.dropPlace?.(doc, e.clientX, e.clientY) ?? { doc, x: e.clientX, y: e.clientY };
  const over = partAt(at);
  const [x, y] = over ? cardPoint(over, { clientX: at.x, clientY: at.y }) : cardPoint(el, e);
  events.pointer(x, y, down, false, { ...screenPoint(el, e), over: over?.dataset.ref ?? "", held: down ? 1 : 0 });
}

/**
 * The parts the pointer is in, by reference. A redraw (after a `put`
 * shows in the message box, MSG-3) puts new elements under the pointer,
 * and the browser then sends pointerenter again: keeping the parts by
 * reference sends mouseEnter once per real entry, never in a loop.
 */
const pointerInside = new Set();

/** The references of the part at `target` and the parts around it. */
function refsAround(target) {
  const refs = new Set();
  for (let n = target?.closest?.("[data-ref]"); n; n = n.parentElement?.closest("[data-ref]")) refs.add(n.dataset.ref);
  return refs;
}

/**
 * Which mouse button, as scripts number them (EVT-16): 1 the main one, 2
 * the middle, 3 the right, which Control-click is on a Mac. 0: another.
 */
export function mouseButton(e) {
  if (e.button === 0 && e.ctrlKey && /Mac/.test(globalThis.navigator?.platform ?? "")) return 3;
  return { 0: 1, 1: 2, 2: 3 }[e.button] ?? 0;
}

/** The press going on: the part pressed and the button, or null. */
let pressing = null;

/** The button held, for `the mouse` and `mouse(3)`. */
function heldButton(e) {
  if (pressing) return pressing.button;
  return e.buttons & 1 ? 1 : e.buttons & 2 ? 3 : e.buttons & 4 ? 2 : 0;
}

/**
 * mouseMove (EVT-18), to the part pressed while a button is down, else to
 * the one under the pointer: only if a script hears it, never two at once,
 * and where the pointer is by then, not every place it went through. A
 * redraw can send a pointermove with no move: that isn't one.
 */
let moved = { ref: "", at: "" };
let moving = false;
function sendMove(ref, x, y, events) {
  const at = `${x},${y}`;
  if (moved.ref === ref && moved.at === at) return;
  moved = { ref, at };
  if (moving || !(events.heard?.(ref, "mouseMove") ?? false)) return;
  moving = true;
  Promise.resolve(events.send(ref, "mouseMove", [String(x), String(y)])).finally(() => {
    moving = false;
    const last = moved;
    if (last.ref === ref && last.at === at) return;
    moved = { ref: "", at: "" };
    sendMove(last.ref, ...last.at.split(","), events);
  });
}

/**
 * mouseWithin (EVT-18), ten times a second to the part under the pointer,
 * with a timer only while a script hears it.
 */
let within = null;
function stayWithin(el, ref, events) {
  if (within?.ref === ref || !(events.heard?.(ref, "mouseWithin") ?? false)) return;
  leaveWithin();
  const doc = el.ownerDocument;
  let busy = false;
  const timer = setInterval(() => {
    // Gone, or its card is being edited now.
    const shown = doc.querySelector(`[data-ref="${CSS.escape(ref)}"]`);
    if (!shown || shown.closest(".xt-editing")) return leaveWithin();
    if (busy) return;
    busy = true;
    Promise.resolve(events.send(ref, "mouseWithin")).finally(() => (busy = false));
  }, 100);
  within = { ref, timer };
}
function leaveWithin() {
  clearInterval(within?.timer);
  within = null;
}

function mouseMessages(el, ref, events) {
  if (!events.pointer) return;
  el.addEventListener("pointerdown", (e) => {
    const button = mouseButton(e);
    if (!button || e.target.closest("[data-ref]") !== el) return;
    // SCL-6: a press on a group's scrollbar only scrolls it.
    if (el.classList.contains("xt-scrolls") && onOwnBar(el, e)) return;
    // A field being typed in hears only the right button (EVT-16), but for
    // the main one's mouseDown.
    const typedIn = (el.matches("textarea, input") && !el.readOnly) || el.isContentEditable;
    if (typedIn && button === 2) return;
    const number = [String(button)];
    pressing = { ref, button };
    // DRG-3: data a script sets from here on starts a drag, once the mouse
    // has moved far enough. A field being typed in has the browser's own.
    const mayDrag = button === 1 && !typedIn && events.drag;
    const delta = mayDrag ? (events.drag(ref, "press").delta ?? 4) : 0;
    let drag = null; // "asking", then the drag, or "none"
    let dragged = false;
    let over = false;
    let letGoAt = null; // where a drag being asked about was let go (DRG-9)
    const giveUp = (k) => {
      if (k.key !== "Escape" || !drag?.end) return;
      k.preventDefault();
      k.stopImmediatePropagation();
      const was = drag;
      drag = "none";
      was.end(null, false);
    };
    const startDrag = async (m) => {
      drag = "asking";
      if (events.heard?.(ref, "dragStart")) await events.send(ref, "dragStart");
      const { offered, text, image } = events.drag(ref, "state");
      // DRG-9: let go while the scripts were still getting it ready, as in a
      // quick drag: it ends where the button came up.
      if (offered && letGoAt) {
        dragFrom(ref, text, image, m, events, shownNow()).end(letGoAt, true);
        return (drag = "none");
      }
      if (!offered || over) return (drag = "none");
      clearInterval(timer);
      el.ownerDocument.addEventListener("keydown", giveUp, true);
      dragged = true;
      drag = dragFrom(ref, text, image, m, events, shownNow());
    };
    // The release comes to the window pressed in: a stack's own system
    // window, not always this page's (STA-11).
    const pressedIn = e.view ?? globalThis;
    const [x, y] = cardPoint(el, e);
    events.pointer(x, y, button === 1, true, { ...screenPoint(el, e), over: ref, held: button });
    // EVT-21: a mouseDown handler that says `grab me` makes the control
    // follow the pointer until the button is let go.
    let grab = null;
    Promise.resolve(events.send(ref, "mouseDown", number)).then(() => {
      const shown = shownNow();
      if (over || shown.dataset.grabbed !== "true") return;
      const r = shown.getBoundingClientRect();
      grab = { x: e.clientX, y: e.clientY, left: r.left, top: r.top, dx: 0, dy: 0 };
    });
    // mouseStillDown only for a script that hears it (EVT-12): otherwise
    // no timer at all while the button is held.
    let busy = false;
    const stillHeard = events.heard?.(ref, "mouseStillDown") ?? true;
    const timer = stillHeard
      ? setInterval(() => {
          if (busy) return;
          busy = true;
          Promise.resolve(events.send(ref, "mouseStillDown", number)).finally(() => (busy = false));
        }, 100)
      : null;
    // Control-click is the right button: not a click of the main one too.
    const stopClick = (c) => c.stopImmediatePropagation();
    if (button === 3 && e.button === 0) {
      el.addEventListener("click", stopClick, { capture: true });
      setTimeout(() => el.removeEventListener("click", stopClick, { capture: true }), 1000);
    }
    const shownNow = () => (el.isConnected ? el : (el.ownerDocument.querySelector(`[data-ref="${CSS.escape(ref)}"]`) ?? el));
    const move = (m) => {
      // A menu of the system's took the release (MNU-32): it is over.
      if (m.buttons === 0) return done(m);
      if (drag?.follow) return drag.follow(m);
      if (grab) {
        // Moved as one piece on the page; the engine hears where it ended.
        Object.assign(grab, { dx: m.clientX - grab.x, dy: m.clientY - grab.y });
        shownNow().style.translate = `${grab.dx / zoomOf(shownNow().closest(".xt-card"))}px ${grab.dy / zoomOf(shownNow().closest(".xt-card"))}px`;
        const [mx, my] = cardPoint(shownNow(), m);
        return sendMove(ref, mx, my, events);
      }
      if (mayDrag && !drag && Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) >= delta) startDrag(m);
      const [mx, my] = cardPoint(shownNow(), m);
      sendMove(ref, mx, my, events);
    };
    // EVT-28: told on the way down to the part, whose own listener sends
    // mouseUp: in it `the mouse` is up already.
    let told = false;
    const letGo = (up) => {
      if (told) return;
      told = true;
      tellPointer(shownNow(), up, false, events);
    };
    const done = (up) => {
      clearInterval(timer);
      over = true;
      if (grab && (grab.dx || grab.dy)) {
        const shown = shownNow();
        const [left, top] = cardPoint(shown, { clientX: grab.left + grab.dx, clientY: grab.top + grab.dy });
        events.set(ref, "topLeft", `${left},${top}`, true);
      }
      pressing = null;
      if (drag === "asking" && up.type === "pointerup") letGoAt = up;
      el.ownerDocument.removeEventListener("keydown", giveUp, true);
      letGo(up);
      // A handler that changed what is shown (a `put` showing in the
      // message box, MSG-3) redraws the screen between press and release,
      // and a browser sends "click" only when both land on the same
      // element. So when the pressed element is gone, the release sends
      // mouseUp itself, if it is over the same part, found again by
      // reference. Locked fields send theirs on release already, and so
      // do list fields (a div, with no readOnly), so one click is one
      // mouseUp (TRV-1, 2026-12-22).
      //
      // Only the main button clicks: the others' mouseUp is always sent
      // here. Let go elsewhere, it is mouseRelease (EVT-17), but not over a
      // menu the press opened.
      if (dragged) {
        // The end of a drag is no click, and no mouseRelease.
        el.addEventListener("click", stopClick, { capture: true, once: true });
        const clicksAgain = () => el.removeEventListener("click", stopClick, { capture: true });
        setTimeout(clicksAgain, 0);
        // A browser may keep the timer waiting while the mouse is used: a
        // click that starts with a new press is always one.
        pressedIn.addEventListener("pointerdown", clicksAgain, { capture: true, once: true });
        drag.end?.(up, up.type === "pointerup");
      } else if (up.type === "pointerup") {
        const at = el.ownerDocument.elementFromPoint(up.clientX, up.clientY);
        const over = at?.closest("[data-ref]")?.dataset.ref === ref;
        if (over) {
          const sendsItsOwn = el.readOnly || el.classList?.contains("xt-list") || el.dataset?.upOnRelease === "true";
          if (button !== 1 || (!el.isConnected && !sendsItsOwn)) events.send(ref, "mouseUp", number);
        } else if (!at?.closest(".xt-menu") && !(typedIn && button === 1)) {
          events.send(ref, "mouseRelease", number);
        }
      }
      pressedIn.removeEventListener("pointermove", move);
      pressedIn.removeEventListener("pointerup", letGo, { capture: true });
      pressedIn.removeEventListener("pointerup", done);
      pressedIn.removeEventListener("pointercancel", done);
    };
    pressedIn.addEventListener("pointermove", move);
    pressedIn.addEventListener("pointerup", letGo, { capture: true });
    pressedIn.addEventListener("pointerup", done);
    pressedIn.addEventListener("pointercancel", done);
  });
  // A part left while the screen was redrawn got no pointerleave: its
  // mouseLeave is sent as soon as the pointer is known to be elsewhere, and
  // before the mouseEnter of where it is (EVT-19).
  const leaveOthers = (at) => {
    const around = refsAround(at);
    for (const left of [...pointerInside]) {
      if (around.has(left)) continue;
      pointerInside.delete(left);
      events.send(left, "mouseLeave");
    }
  };
  el.addEventListener("pointerenter", (e) => {
    // What is under the pointer, and not this: a group is entered before
    // the part of it that is.
    leaveOthers(el.ownerDocument.elementFromPoint(e.clientX, e.clientY) ?? el);
    if (pointerInside.has(ref)) return;
    pointerInside.add(ref);
    events.send(ref, "mouseEnter");
  });
  el.addEventListener("pointerleave", () => {
    if (within?.ref === ref) leaveWithin();
    if (pointerInside.delete(ref)) events.send(ref, "mouseLeave");
  });
  el.addEventListener("pointermove", (e) => {
    // One drawn again by what this very move sent (BKD-8) is in nothing any
    // more, though the pointer is still in all it was in.
    if (e.target.isConnected) leaveOthers(e.target);
    // The innermost part under the pointer says where it is.
    if (e.target.closest("[data-ref]") !== el) return;
    const [x, y] = cardPoint(el, e);
    const held = heldButton(e);
    // EVT-19: over a field, the character under the pointer, for the
    // mouseChunk and the rest.
    const char = charUnder(el, e.clientX, e.clientY);
    events.pointer(x, y, held === 1, false, { ...screenPoint(el, e), over: ref, held, ...(char === null ? {} : { char }) });
    // One entered with a button down hears nothing until it is let go.
    if (held) return;
    sendMove(ref, x, y, events);
    stayWithin(el, ref, events);
  });
}

/**
 * A list field (LFD-1, LFD-4) or a locked table (TBL-1, TBL-2): a row for
 * each line, hilited when chosen, cut into cells at the tab stops, with
 * grid lines and a header row. In a list, a press chooses lines (the
 * engine decides which, and sends selectionChanged); the release sends
 * mouseUp, or mouseRelease when the press was below the lines. Up and Down
 * move the choice.
 */
function listField(doc, el, d, events) {
  const { isList, editable, columns, align, hGrid, vGrid, header } = d.rows;
  el.classList.add("xt-list");
  if (hGrid) el.classList.add("xt-hgrid");
  if (vGrid) el.classList.add("xt-vgrid");
  if (d.rows.sunken) {
    el.classList.add("xt-hilite-3d");
    const [dark, light] = d.rows.sunken;
    if (dark) el.style.setProperty("--xt-3d-dark", cssColor(dark));
    if (light) el.style.setProperty("--xt-3d-light", cssColor(light));
  }
  el.tabIndex = 0;
  el.setAttribute("role", isList ? "listbox" : "table");
  // A line's cells, one at each column (the rest of a line past the last
  // column goes in that one), or the whole line where there are none.
  const fill = (row, text) => {
    if (!columns) {
      // An empty line still has its height.
      row.textContent = text || "\u200b";
      return;
    }
    const cells = text.split("\t");
    const count = Math.max(cells.length, vGrid || editable ? columns.length : 0);
    let tallest = 1;
    for (let c = 0; c < Math.min(count, columns.length); c++) {
      const cell = doc.createElement("span");
      cell.className = "xt-cell";
      cell.dataset.column = String(c + 1);
      cell.style.left = `${(d.rows.left ?? 0) + columns[c].left}px`;
      cell.style.width = `${columns[c].width}px`;
      if (align[c]) cell.style.textAlign = align[c];
      // A soft return, numToChar(11), breaks a line inside its cell
      // without starting a row (TBL-11); so does Unicode's line separator,
      // numToCodepoint(0x2028), which other programs use.
      const shown = ((c === columns.length - 1 ? cells.slice(c).join("\t") : cells[c]) ?? "").replace(/[\v\u2028]/g, "\n");
      tallest = Math.max(tallest, shown.split("\n").length);
      cell.textContent = shown;
      row.append(cell);
    }
    // The row is as tall as its tallest cell.
    row.append(Array(tallest).fill("\u200b").join("\n"));
  };
  if (header) {
    const row = doc.createElement("div");
    row.className = "xt-list-row xt-header";
    row.setAttribute("role", "row");
    fill(row, header.join("\t"));
    el.append(row);
  }
  for (const [i, line] of d.list.entries()) {
    const row = doc.createElement("div");
    row.className = "xt-list-row";
    row.dataset.line = String(i + 1);
    row.setAttribute("role", isList ? "option" : "row");
    if (isList) row.setAttribute("aria-selected", String(line.hilited));
    if (line.hilited) row.classList.add("xt-hilited");
    if (d.lineCss) {
      Object.assign(row.style, d.lineCss(i + 1));
      markLine(row, d.lineMark(i + 1));
    }
    fill(row, line.text);
    el.append(row);
  }
  if (editable && columns) {
    cellEditing(doc, el, d, events);
    return;
  }
  if (!isList) return;
  el.addEventListener("pointerdown", (e) => {
    if (mouseButton(e) !== 1 || !events.listClick) return;
    const line = Number(e.target.closest?.(".xt-list-row")?.dataset.line ?? 0);
    pressedList = { ref: d.ref, line, taken: events.listClick(d.ref, line, e.shiftKey, e.metaKey || e.ctrlKey) };
  });
  el.addEventListener("pointerup", async (e) => {
    const pressed = pressedList;
    pressedList = null;
    if (e.button !== 0 || !pressed || pressed.ref !== d.ref) return;
    // The press drew the list again, so the browser couldn't give this new
    // one the keyboard (LFD-7).
    if (doc.activeElement !== el && d.traversal !== false) el.focus({ preventScroll: true });
    if (await pressed.taken) events.send(d.ref, pressed.line === 0 ? "mouseRelease" : "mouseUp");
    else events.send(d.ref, "mouseUp");
  });
  // LFD-7: the arrows go to the list, which has the keyboard, and move the
  // choice unless a handler takes them. The page's own key listeners leave
  // them alone (`keyTarget`), so no other stack hears them.
  el.addEventListener("keydown", async (e) => {
    const step = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (!isListKey(e) || !events.listClick || d.traversal === false) return;
    e.preventDefault();
    if (events.key) {
      if (events.heard?.(d.ref, "rawKeyDown") && !(await events.key(d.ref, "rawKeyDown", [String(keyCode(e))]))) return;
      if (!(await events.key(d.ref, ...keyMessage(e, false)))) return;
    }
    if (!step) return;
    // The list as it is now: a handler, or the key before, may have
    // changed it and drawn it again.
    const now = doc.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`) ?? el;
    const rows = [...now.querySelectorAll(".xt-list-row[data-line]")];
    const chosen = rows.filter((r) => r.classList.contains("xt-hilited")).map((r) => Number(r.dataset.line));
    const from = step < 0 ? (chosen[0] ?? rows.length + 1) : (chosen.at(-1) ?? 0);
    events.listClick(d.ref, Math.min(rows.length, Math.max(1, from + step)), false, false);
  });
}

/** Whether a key is one a list with the keyboard takes itself (LFD-7). */
function isListKey(e) {
  return /^Arrow(Up|Down|Left|Right)$/.test(e.key) && !e.metaKey && !e.ctrlKey && !e.altKey && !e.isComposing;
}

/**
 * KEY-15 (maintainer, 2026-12-31): the control that has the keyboard, by
 * reference: it gets the keys pressed there, on its own message path, and
 * no other stack does. Null where that is the front card: nothing has the
 * keyboard, its `traversalOn` is false (FOC-1), its card is being edited, or
 * it is the button `clicked`, which only has it from a click, as a Mac's
 * buttons don't. `own`: a list, which sends the
 * arrows' messages itself (LFD-7).
 */
export function keyTarget(e, clicked = null) {
  const part = e.target?.closest?.("[data-ref]");
  if (!part || part.matches(".xt-card, [data-no-keys]") || part.closest(".xt-editing")) return null;
  if (part.tagName === "BUTTON" && part.dataset.ref === clicked) return null;
  return { ref: part.dataset.ref, own: !!e.target.closest(".xt-list[role=listbox]") && isListKey(e) };
}

/**
 * Editing an unlocked table's cells (TBL-9 to TBL-11). A click on a cell
 * opens an editor over it, and the engine sends openCell. Leaving the cell
 * puts its text in and sends closeCell if it changed: Return moves down,
 * Tab and Shift-Tab across (to the next or the row before at the ends),
 * a click elsewhere just leaves; Escape leaves without changing it.
 * Shift-Return and Option-Return type a soft return, which the cell keeps
 * as numToChar(11).
 */
function cellEditing(doc, el, d, events) {
  const { columns } = d.rows;
  // Tab goes through the columns the field shows.
  const across = columns.length;
  const rowsShown = d.list.length;
  const cellAt = (row, column) =>
    el.querySelector(`.xt-list-row[data-line="${row}"] .xt-cell[data-column="${column}"]`);
  const textOf = (row, column) =>
    (d.list[row - 1]?.text.split("\t")[column - 1] ?? "").replaceAll("\v", "\n");
  const open = (row, column, announce, was = null) => {
    let cell = cellAt(row, column);
    if (!cell) {
      // A row past the last: draw an empty one to type in. The description
      // is kept (BKD-13), so it isn't added there; no text reads as empty.
      if (row !== rowsShown + 1) return;
      const blank = doc.createElement("div");
      blank.className = "xt-list-row";
      blank.dataset.line = String(row);
      blank.setAttribute("role", "row");
      for (const [c, col] of columns.entries()) {
        const span = doc.createElement("span");
        span.className = "xt-cell";
        span.dataset.column = String(c + 1);
        span.style.left = `${col.left}px`;
        span.style.width = `${col.width}px`;
        blank.append(span);
      }
      blank.append("\u200b");
      el.append(blank);
      cell = cellAt(row, column);
      if (!cell) return;
    }
    // What was typed and selected, kept across a redraw; a cell opens
    // with all its text selected, so typing replaces it.
    const typed = was?.typed ?? textOf(row, column);
    editingCell = { ref: d.ref, row, column, typed, chosen: was?.chosen ?? [0, typed.length] };
    if (announce) events.cellEvent?.(d.ref, row, column, null);
    const editor = doc.createElement("textarea");
    editor.className = "xt-cell-editor";
    editor.value = editingCell.typed;
    editor.spellcheck = false;
    cell.textContent = "";
    cell.append(editor);
    const remember = () => {
      if (editingCell?.ref !== d.ref || !editor.isConnected) return;
      editingCell.typed = editor.value;
      editingCell.chosen = [editor.selectionStart, editor.selectionEnd];
    };
    for (const type of ["input", "select", "keyup", "pointerup"]) editor.addEventListener(type, remember);
    const [from, to] = editingCell.chosen;
    const focus = () => {
      editor.focus();
      editor.setSelectionRange(from, to);
    };
    // Drawn again, the editor isn't on the page yet: focus it once it is,
    // after the redraw has put the focus back on the field.
    if (editor.isConnected) focus();
    else setTimeout(() => editor.isConnected && focus(), 0);
    let left = false;
    // Leave the cell: keep (or not) its text, then perhaps open another.
    const leave = (keep, next) => {
      if (left) return;
      left = true;
      const text = editor.value.replaceAll("\n", "\v");
      editingCell = next ? { ref: d.ref, ...next } : null;
      if (keep) events.cellEvent?.(d.ref, row, column, text);
      editor.remove();
      cell.textContent = (keep ? text : textOf(row, column).replaceAll("\n", "\v")).replaceAll("\v", "\n");
      if (next) open(next.row, next.column, true);
    };
    editor.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        leave(false, null);
        el.focus();
      } else if (e.key === "Enter" && (e.shiftKey || e.altKey)) {
        // A soft return, typed here so every browser types the same.
        e.preventDefault();
        editor.setRangeText("\n", editor.selectionStart, editor.selectionEnd, "end");
      } else if (e.key === "Enter") {
        e.preventDefault();
        leave(true, { row: row + 1, column });
      } else if (e.key === "Tab") {
        e.preventDefault();
        const step = e.shiftKey ? -1 : 1;
        let [r, c] = [row, column + step];
        if (c > across) [r, c] = [row + 1, 1];
        if (c < 1) [r, c] = [row - 1, across];
        leave(true, r >= 1 ? { row: r, column: c } : null);
      }
    });
    // A click elsewhere leaves the cell. The field being drawn again also
    // takes the editor away, which some browsers report as a blur: then
    // the editor is gone, and the new drawing opens it again.
    editor.addEventListener("blur", () => {
      setTimeout(() => {
        if (editor.isConnected && doc.activeElement !== editor) leave(true, null);
      }, 0);
    });
  };
  el.tabIndex = 0;
  el.setAttribute("role", "grid");
  // A press on a cell mustn't focus the field itself: the editor takes it.
  el.addEventListener("mousedown", (e) => {
    if (!e.target.closest(".xt-cell-editor") && e.target.closest?.(".xt-cell")) e.preventDefault();
  });
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest(".xt-cell-editor")) return;
    const cell = e.target.closest?.(".xt-cell");
    const row = Number(cell?.closest(".xt-list-row")?.dataset.line ?? 0);
    if (!cell || !row) return;
    e.preventDefault();
    open(row, Number(cell.dataset.column), true);
  });
  // Drawn again after the engine ran: the editor opens where it was,
  // without a second openCell.
  if (editingCell?.ref === d.ref) open(editingCell.row, editingCell.column, false, editingCell);
}

/** The field or combo box a press began on, `{ ref, el }` (EVT-25). */
let pressedText = null;

/**
 * A field's messages (EVT-3): openField on focus; closeField on leaving if
 * the text changed, else exitField; and keyDown with the key, and
 * returnInField for Return, before the key is typed: the key is typed only
 * if no handler took the message or it was passed (EVT-1); and arrowKey
 * for the arrows (KEY-5). A combo box's text is its `label`, has one line,
 * and takes Return itself (`onReturn`, MNU-43); its list is `within` it.
 * Gives back what tells the engine the person left it.
 */
function fieldMessages(el, ref, events, { property = "text", onReturn = null, within = null } = {}) {
  if (!events.key) return () => {};
  // Would a handler hear this message (EVT-12)? No, if it can't be asked.
  const hears = (message) => !!events.heard?.(ref, message);
  // Tell the engine what the person selects, in characters (SEL-2).
  const report = () => {
    // The engine's selection is always in a field, never a combo box.
    if (restoring || !events.selection || property !== "text") return;
    const [start, end] = [toChars(el.value, el.selectionStart), toChars(el.value, el.selectionEnd)];
    events.selection(ref, start, end, shownSelection);
    // selectionChanged as the person moves the caret or selects (KEY-11);
    // typing moves it too, but is textChanged's.
    const at = `${start},${end}`;
    if (reported.get(ref) === at) return;
    reported.set(ref, at);
    if (!typing) tellField(ref, "selectionChanged", events);
  };
  let typing = false;
  el.addEventListener("input", () => {
    typing = true;
    report();
    typing = false;
    tellField(ref, "textChanged", events);
  });
  for (const name of ["select", "keyup", "mouseup", "focus"]) el.addEventListener(name, report);
  // EVT-25: a press can redraw the card (text typed elsewhere wasn't drawn
  // yet) before the browser moves the focus, which then goes nowhere: the
  // field pressed is gone. The one drawn in its place takes the focus on
  // the release, with the caret where the pointer is.
  el.addEventListener("pointerdown", (e) => {
    pressedText = e.button === 0 ? { ref, el } : null;
  });
  el.addEventListener("pointerup", (e) => {
    const pressed = pressedText;
    pressedText = null;
    if (pressed?.ref !== ref || pressed.el === el || el.ownerDocument.activeElement === el) return;
    // Not one that a press gives no focus (FOC-3).
    if (el.readOnly && el.dataset.noKeys !== undefined) return;
    el.focus();
    const at = el.ownerDocument.caretPositionFromPoint?.(e.clientX, e.clientY);
    if (at?.offsetNode === el) el.setSelectionRange?.(at.offset, at.offset);
  });
  // Where a click landed in the text, for the clickLine and the rest
  // (EVT-5): the caret is there once the button comes up, before the
  // click's mouseUp is sent.
  el.addEventListener("pointerup", () => {
    if (!events.pointer) return;
    events.clickChar?.(ref, toChars(el.value, el.selectionStart));
  });
  el.addEventListener("focus", () => {
    // Back from its list, a combo box was never left.
    if (restoring || (within && openFields.has(ref))) return;
    openFields.set(ref, el.value);
    events.send(ref, "openField");
  });
  const leave = () => {
    if (restoring || !openFields.has(ref)) return;
    const before = openFields.get(ref);
    openFields.delete(ref);
    // A combo box left from its list may have been redrawn since.
    const now = el.isConnected ? el : (el.ownerDocument.querySelector(`[data-ref="${CSS.escape(ref)}"]`) ?? el);
    events.send(ref, now.value === before ? "exitField" : "closeField");
  };
  el.addEventListener("blur", (e) => {
    if (!within?.(e.relatedTarget)) leave();
  });
  el.addEventListener("keydown", async (e) => {
    if (e.key === "Tab" && !e.ctrlKey && !e.metaKey && !e.altKey) {
      // tabKey (KEY-1): unless a handler refuses it, focus moves to the
      // next field on the card (Shift-Tab: the previous), wrapping around.
      e.preventDefault();
      const back = e.shiftKey;
      const passed = await events.key(ref, "tabKey", []);
      if (!passed) return;
      const doc = el.ownerDocument;
      const here = doc.querySelector(`[data-ref="${CSS.escape(ref)}"]`) ?? el;
      const card = here?.closest(".xt-card");
      if (!card) return;
      const all = typingStops(card);
      // GRP-8: a tab group counts once, by its first field; the rest of
      // the one this field is in are passed by.
      const mine = tabGroup(here);
      const fields = all.filter((f) => {
        const group = tabGroup(f);
        return f === here || !group || (group !== mine && all.find((o) => tabGroup(o) === group) === f);
      });
      const at = fields.indexOf(here);
      if (fields.length) fields[(at + (back ? -1 : 1) + fields.length) % fields.length].focus();
      return;
    }
    if (el.readOnly || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    // KEY-6: rawKeyDown first, if something hears it. Keys the page types
    // itself (characters, Return, Enter) wait for it and are typed only if
    // it was passed; keys the browser edits with (arrows, Backspace) can't
    // be held back, so for them rawKeyDown is only a notice.
    const code = keyCode(e);
    const own = keyMessage(e, true);
    const typedHere = e.key === "Enter" || e.key.length === 1;
    if (code > 0 && hears("rawKeyDown")) {
      if (typedHere) {
        e.preventDefault();
        const passed = await events.key(ref, "rawKeyDown", [String(code)]);
        if (!passed) return;
        return typeKey(e.key === "Enter" ? "\n" : e.key, own);
      }
      events.key(ref, "rawKeyDown", [String(code)]);
    }
    // KEY-8, KEY-9: Escape and the function keys, to a field that hears them.
    if (own && (own[0] === "escapeKey" || own[0] === "functionKey")) {
      let passed = true;
      if (hears(own[0])) {
        e.preventDefault();
        passed = await events.key(ref, own[0], own[1]);
      }
      if (passed && own[0] === "escapeKey") events.escaped?.();
      return;
    }
    const arrow = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" }[e.key];
    if (arrow && !e.shiftKey && tabGroup(el)) {
      // GRP-8: to the next field of the group, or the one before.
      e.preventDefault();
      if (!(await events.key(ref, "arrowKey", [arrow]))) return;
      const here = el.ownerDocument.querySelector(`[data-ref="${CSS.escape(ref)}"]`) ?? el;
      const fields = typingStops(tabGroup(here) ?? here);
      const step = arrow === "left" || arrow === "up" ? -1 : 1;
      if (fields.length) fields[(fields.indexOf(here) + step + fields.length) % fields.length].focus();
      return;
    }
    if (arrow && !e.shiftKey) {
      // arrowKey goes to the field (KEY-5). The caret moves at once, as the
      // browser moves it (it knows where wrapped lines break); if a handler
      // takes the message and leaves the text alone, the caret goes back.
      const [start, end, way] = [el.selectionStart, el.selectionEnd, el.selectionDirection];
      const before = el.value;
      events.key(ref, "arrowKey", [arrow]).then((passed) => {
        if (passed) return;
        // A tick later: a quick handler can answer before the browser has
        // moved the caret, which it does once this keydown is over.
        setTimeout(() => {
          const field = el.isConnected ? el : el.ownerDocument.querySelector(`[data-ref="${CSS.escape(ref)}"]`);
          if (field?.setSelectionRange && field.value === before) field.setSelectionRange(start, end, way);
        }, 0);
      });
      return;
    }
    const typed = e.key === "Enter" ? "\n" : e.key.length === 1 ? e.key : null;
    if (typed === null) return;
    e.preventDefault();
    await typeKey(typed, own);
  });
  // Letting go of a key: rawKeyUp and keyUp, to a field that hears them (KEY-7).
  el.addEventListener("keyup", (e) => {
    if (e.ctrlKey || e.metaKey || e.isComposing) return;
    for (const [message, args] of keyUpMessages(e)) {
      if (hears(message)) events.key(ref, message, args);
    }
  });
  /**
   * Send a typed key's message (keyDown, returnInField, or for the keypad's
   * Enter enterInField, KEY-8) and type it unless a handler took it.
   */
  async function typeKey(typed, own) {
    const message = own?.[0] === "enterInField" ? "enterInField" : typed === "\n" ? "returnInField" : "keyDown";
    const passed = await events.key(ref, message, typed === "\n" ? [] : [typed]);
    if (!passed) return;
    if (typed === "\n" && onReturn) return onReturn();
    // Type it into the field as it is now (a redraw may have replaced it).
    const part = el.isConnected ? el : el.ownerDocument.querySelector(`[data-ref="${CSS.escape(ref)}"]`);
    const field = part?.comboText ?? part;
    if (!field) return;
    if (field.insertTyped) {
      field.insertTyped(typed);
    } else if (insertAsTyped(field, typed)) {
      return; // Its input event told the engine.
    } else {
      const [a, b] = [field.selectionStart, field.selectionEnd];
      field.value = field.value.slice(0, a) + typed + field.value.slice(b);
      field.setSelectionRange(a + typed.length, a + typed.length);
    }
    events.set(ref, property, field.value);
    // PAR-5: the two lines look as the engine now says they do.
    if (typed === "\n" && field.querySelector(".xt-line")) events.redraw?.();
  }
  return leave;
}

/** The fields and combo boxes in an element that Tab stops at, in order: not
 *  one whose traversalOn is false (FOC-1). */
function typingStops(within) {
  return [...within.querySelectorAll(".xt-field, .xt-menumode-combobox")].filter((f) => !f.hidden && !f.disabled && f.dataset.noKeys === undefined);
}

/** The group with tabGroupBehavior a control is in (GRP-8), or null. */
function tabGroup(el) {
  return el?.closest('[data-tab-group="true"]') ?? null;
}

/**
 * KEY-14: what a character typed with a modifier key held sends, as
 * [message, character], or null: commandKeyDown with Command, or Control
 * where there is no Command key; controlKeyDown with a Mac's Control; and
 * optionKeyDown with Option or Alt. AltGr types ordinary characters, and
 * keys that type none (Return, the arrows, a dead key) have their own.
 */
export function modifierMessage(e, mac = isMacPlatform()) {
  if (e.isComposing || [...String(e.key ?? "")].length !== 1 || e.getModifierState?.("AltGraph")) return null;
  if (mac ? e.metaKey : e.ctrlKey) return ["commandKeyDown", e.key];
  if (mac && e.ctrlKey) return ["controlKeyDown", e.key];
  if (e.altKey) return ["optionKeyDown", e.key];
  return null;
}

/** Type a character into a field as the person does (KEY-14). */
export function typeInto(field, text) {
  return insertAsTyped(field, text);
}

/**
 * Put text at a field's selection as the browser does when a person types:
 * undo takes it back, and the field's input event is sent. Setting `value`
 * does neither, and forgets what could be undone before. False where the
 * browser can't, or the field hasn't the focus.
 */
function insertAsTyped(field, text) {
  const doc = field.ownerDocument;
  if (doc.activeElement !== field || !doc.execCommand) return false;
  // No beforeinput event comes for this (KEY-12).
  if (field.tagName === "TEXTAREA" && field.dataset.ref) noteText(field, field.dataset.ref);
  const before = field.value;
  const selected = field.selectionStart !== field.selectionEnd;
  return doc.execCommand("insertText", false, text) && (selected || field.value !== before);
}

/**
 * What a window frame shows (CLAUDE.md 5.23): `default` by mode (ordinary
 * windows: title, minimize, maximize, close; palettes: title and close;
 * modal: title only), empty for no frame at all, or a list of `title`,
 * `close`, `minimize`, `maximize`.
 */
export function parseDecorations(text, mode) {
  const t = String(text ?? "default").trim().toLowerCase();
  let parts;
  if (t === "default") {
    parts =
      mode === "palette" ? ["title", "close"] : mode === "modal" ? ["title"] : ["title", "minimize", "maximize", "close"];
  } else {
    parts = t.split(/[\s,]+/).filter(Boolean);
  }
  const has = (p) => parts.includes(p);
  return {
    frame: t !== "",
    title: has("title"),
    close: has("close"),
    minimize: has("minimize"),
    maximize: has("maximize"),
  };
}

/**
 * WIN-51: where a fullscreen stack's card goes in the room there is: how
 * much larger it is drawn, across and down, and its top left corner, as
 * OpenXTalk's Dictionary describes the modes. `resize` (the empty mode)
 * isn't scaled: the stack becomes that size.
 */
export function fullscreenPlace(mode, card, room) {
  const [x, y] = [room.width / card.width, room.height / card.height];
  const one = { letterbox: Math.min(x, y), showall: Math.min(x, y), noborder: Math.max(x, y) }[mode] ?? 1;
  const [across, down] = mode === "exactfit" ? [x, y] : [one, one];
  if (mode === "resize") return { across: 1, down: 1, left: 0, top: 0 };
  return {
    across,
    down,
    left: Math.round((room.width - card.width * across) / 2),
    top: Math.round((room.height - card.height * down) / 2),
  };
}

/** The rect a fullscreen stack in the empty mode should have (WIN-51). */
export function fullscreenRect(w, room) {
  const above = w.menubar.length ? MENUBAR_HEIGHT : 0;
  return `0,${above},${Math.round(room.width)},${Math.round(room.height)}`;
}

/** A stack that covers the screen (WIN-50): its menubar, then its card. */
function buildFullscreen(doc, w, events, screenSize) {
  const above = w.menubar.length ? MENUBAR_HEIGHT : 0;
  const room = { width: screenSize.width, height: Math.max(1, screenSize.height - above) };
  const place = fullscreenPlace(w.fullscreen, w.content, room);
  const card = { ...w.card, viewport: undefined, scale: place.across };
  if (place.down !== place.across) card.stretch = place.down / place.across;
  const frame = buildWindow(doc, { ...w, scale: 1, card }, events, screenSize);
  frame.classList.add("xt-fullscreen", `xt-full-${w.fullscreen}`);
  Object.assign(frame.style, { left: "0", top: "0", width: `${screenSize.width}px`, height: `${screenSize.height}px` });
  // Around the card: black, or with showAll its own color, as what it has
  // outside its rect shows there.
  const surface = doc.createElement("div");
  surface.className = "xt-full-room";
  if (w.fullscreen === "showall" && w.card.background) surface.style.background = w.card.background;
  const holder = doc.createElement("div");
  Object.assign(holder.style, { position: "absolute", left: `${place.left}px`, top: `${place.top}px` });
  const cardEl = frame.querySelector(":scope > .xt-card");
  cardEl.replaceWith(surface);
  surface.append(holder);
  holder.append(cardEl);
  return frame;
}

/** Windows that were maximized, and the rect to go back to (by ref). */
const maximized = new Map();

function buildWindow(doc, w, events, screenSize) {
  // Plain <div>s, so the hosting page's styles for <section> and <header>
  // never leak into the frame; ARIA roles say what they are.
  const frame = doc.createElement("div");
  // The frame looks light or dark with its own stack (THM-4), not only
  // with the browser.
  frame.className = `xt-window xt-mode-${w.mode} xt-${w.appearance ?? "light"}${w.top ? " xt-top" : ""}`;
  frame.dataset.ref = w.ref;
  frame.setAttribute("role", w.mode === "modal" ? "dialog" : "region");
  frame.setAttribute("aria-label", w.title);
  if (w.mode === "modal") frame.setAttribute("aria-modal", "true");
  Object.assign(frame.style, {
    left: `${w.box.left}px`,
    top: `${w.box.top}px`,
    width: `${w.box.width}px`,
  });
  if (w.hides) frame.dataset.hide = "true";
  if (w.opacity !== undefined) frame.style.opacity = String(w.opacity); // PRT-19

  if (!w.decorations.frame) frame.classList.add("xt-frameless");
  const bar = doc.createElement("div");
  bar.className = "xt-titlebar";
  bar.style.height = `${w.titleHeight}px`;
  bar.hidden = !w.titleHeight;
  if (w.tearOff) frame.classList.add("xt-tear-off");
  if (isMenuMode(w.mode)) frame.classList.add("xt-stack-menu");
  const title = doc.createElement("span");
  title.className = "xt-title";
  title.textContent = w.tearOff ? "" : w.title;
  const buttons = doc.createElement("span");
  buttons.className = "xt-buttons";
  const windowButton = (cls, label, text, action) => {
    const b = doc.createElement("button");
    b.type = "button";
    b.className = `xt-wbtn ${cls}`;
    b.setAttribute("aria-label", `${label} ${w.title}`);
    b.textContent = text;
    b.addEventListener("pointerdown", (e) => e.stopPropagation());
    b.addEventListener("click", action);
    buttons.append(b);
  };
  // Maximize fills the screen; again goes back to the rect it had.
  const toggleMaximize = () => {
    const before = maximized.get(w.ref);
    if (before) {
      maximized.delete(w.ref);
      events.resize(w.ref, before);
      return;
    }
    const c = w.content;
    maximized.set(w.ref, `${c.left},${c.top},${c.left + c.width},${c.top + c.height}`);
    // A scaled window's rect is in its stack's units (WIN-32).
    const s = w.scale ?? 1;
    const border = (w.box.width - w.content.width * s) / 2;
    const above = w.box.height - w.content.height * s - border;
    const right = Math.round(border + (screenSize.width - 2 * border) / s);
    const bottom = Math.round(above + (screenSize.height - above - border) / s);
    events.resize(w.ref, `${border},${above},${right},${bottom}`);
  };
  if (w.decorations.minimize) windowButton("xt-minimize", "Minimize", "\u2013", () => events.minimize(w.ref));
  if (w.decorations.maximize) {
    const on = maximized.has(w.ref);
    windowButton("xt-maximize", on ? "Restore" : "Maximize", on ? "\u2750" : "\u25a2", toggleMaximize);
    bar.addEventListener("dblclick", toggleMaximize);
  }
  if (w.decorations.close) windowButton("xt-close", "Close", "\u00d7", () => events.close(w.ref));
  bar.append(title, buttons);

  // A click anywhere on a window that is not in front brings it forward,
  // once the press is over (WIN-42, maintainer 2026-12-22: palette buttons
  // were slow to respond): bringing it forward redraws the windows, and
  // done at the press that replaced the part pressed, so the click was
  // lost and a field couldn't take the focus. After the click, the redraw
  // keeps the focus (EVT-3).
  frame.addEventListener("pointerdown", () => {
    if (w.top || isMenuMode(w.mode)) return;
    const view = doc.defaultView;
    const done = () => {
      view.removeEventListener("pointerup", done, true);
      view.removeEventListener("pointercancel", done, true);
      // After the click that follows pointerup.
      view.setTimeout(() => events.focus(w.ref), 0);
    };
    view.addEventListener("pointerup", done, true);
    view.addEventListener("pointercancel", done, true);
  });
  dragByTitleBar(bar, frame, w, events);

  frame.append(bar);
  if (w.menubar.length) frame.append(buildMenubar(doc, w, events));
  const card = buildCard(doc, w.card, w.parts, events, w.editing, w.creating, w.painting, w.creatingStyle);
  // What the select tool chose (PNT-21).
  if (w.paintSelection) {
    const box = parseRect(w.paintSelection);
    const ants = doc.createElement("div");
    ants.className = "xt-selected xt-paint-selection";
    ants.setAttribute("aria-hidden", "true");
    Object.assign(ants.style, { left: `${box.left}px`, top: `${box.top}px`, width: `${box.width}px`, height: `${box.height}px` });
    // The lasso's own shape (PNT-28): marching ants round exactly what it
    // holds, not its box. White under black dashes, so they show on any
    // picture.
    if (w.paintSelectionPath) {
      ants.classList.add("xt-lasso-selection");
      const svg = doc.createElementNS("http://www.w3.org/2000/svg", "svg");
      svg.setAttribute("width", String(box.width));
      svg.setAttribute("height", String(box.height));
      svg.setAttribute("viewBox", `0 0 ${box.width} ${box.height}`);
      for (const cls of ["xt-lasso-under", "xt-lasso-ants"]) {
        const path = doc.createElementNS("http://www.w3.org/2000/svg", "path");
        path.setAttribute("d", w.paintSelectionPath);
        path.setAttribute("class", cls);
        svg.append(path);
      }
      ants.append(svg);
    }
    card.append(ants);
  }
  frame.append(w.card.viewport ? surfaceFor(doc, card, w.card) : card);
  if (w.shape) {
    frame.classList.add("xt-shaped");
    const [width, height] = w.shape.size;
    const mask = `url("${w.shape.src.replace(/["\\\n]/g, encodeURIComponent)}") 0 0 / ${width}px ${height}px no-repeat`;
    card.style.setProperty("-webkit-mask", mask);
    card.style.setProperty("mask", mask);
  }
  if (w.resizable) frame.append(...resizeEdges(doc, frame, card, w, events));
  return frame;
}

/**
 * The scrolling viewport a card with its own scaleFactor is drawn in
 * (WIN-33): the window's content area, with the card's color around a card
 * drawn smaller than it.
 */
function surfaceFor(doc, card, d) {
  const surface = doc.createElement("div");
  surface.className = "xt-surface";
  Object.assign(surface.style, {
    width: `${d.viewport.width}px`,
    height: `${d.viewport.height}px`,
    overflow: "auto",
    ...(d.background ? { background: d.background } : {}),
  });
  surface.append(card);
  return surface;
}

/** The smallest a window's card can be made with the mouse. */
const MIN_CARD = { width: 80, height: 40 };

/**
 * What resizes a window with the mouse (WIN-17): its four edges and four
 * corners, each with the system's cursor for that way, and a grip drawn in
 * the bottom-right corner, so people can see that it resizes. The frame
 * follows the pointer; the engine gets the new rect on release, as for the
 * title bar. An edge at the left or top moves the window as well.
 */
function resizeEdges(doc, frame, card, w, events) {
  const zones = ["n", "s", "e", "w", "nw", "ne", "sw", "se"].map((side) => {
    const zone = doc.createElement("div");
    zone.className = `xt-edge xt-edge-${side}`;
    zone.dataset.side = side;
    return zone;
  });
  const grip = doc.createElement("div");
  grip.className = "xt-grip";
  grip.dataset.side = "se";
  for (const el of [...zones, grip]) {
    el.setAttribute("aria-hidden", "true");
    resizeFrom(el, frame, card, w, events);
  }
  return [...zones, grip];
}

/**
 * Dragging `el` moves the sides of the window its `data-side` names. The
 * engine is told as the window changes (WIN-21), not only on release, so
 * resizeStack handlers (the geometry library's among them) lay the card out
 * again while it is dragged: each new size goes once the one before is
 * done. Each resize draws the screen again, grip and frame included, so
 * the drag follows the pointer on the page, and draws on the frame shown
 * now.
 */
function resizeFrom(el, frame, card, w, events) {
  const side = el.dataset.side;
  el.addEventListener("pointerdown", (start) => {
    if (start.button !== 0) return;
    start.preventDefault();
    start.stopPropagation();
    if (!w.top) events.focus(w.ref);
    const view = el.ownerDocument.defaultView;
    const c = w.content;
    let rect = { ...c };
    let sent = { ...c };
    let sending = null;
    const text = (r) => `${r.left},${r.top},${r.left + r.width},${r.top + r.height}`;
    const same = (a, b) => a.left === b.left && a.top === b.top && a.width === b.width && a.height === b.height;
    // The newest size, unless it was sent last or one is on its way.
    const send = () => {
      if (sending || same(rect, sent)) return sending;
      maximized.delete(w.ref);
      sent = { ...rect };
      sending = Promise.resolve(events.resize(w.ref, text(sent))).finally(() => {
        sending = null;
        send();
      });
      return sending;
    };
    const onMove = (e) => {
      rect = resizedRect(c, side, Math.round(e.clientX - start.clientX), Math.round(e.clientY - start.clientY), w.limits, w.scale);
      const shown = frame.isConnected ? frame : el.ownerDocument.querySelector(`.xt-window[data-ref="${CSS.escape(w.ref)}"]`);
      const shownCard = shown === frame ? card : shown?.querySelector(".xt-card");
      if (shown) {
        shown.style.left = `${w.box.left + rect.left - c.left}px`;
        shown.style.top = `${w.box.top + rect.top - c.top}px`;
        shown.style.width = `${w.box.width + (rect.width - c.width) * (w.scale ?? 1)}px`;
      }
      if (shownCard) {
        shownCard.style.width = `${rect.width}px`;
        shownCard.style.height = `${rect.height}px`;
        // A card with its own scale shows through a viewport (WIN-33).
        const surface = shownCard.parentElement;
        if (surface?.classList.contains("xt-surface")) {
          surface.style.width = `${rect.width * (w.scale ?? 1)}px`;
          surface.style.height = `${rect.height * (w.scale ?? 1)}px`;
        }
      }
      send();
    };
    const onUp = async () => {
      view.removeEventListener("pointermove", onMove);
      view.removeEventListener("pointerup", onUp);
      view.removeEventListener("pointercancel", onUp);
      // The last size, after any still on its way.
      while (sending) await sending;
      send();
    };
    view.addEventListener("pointermove", onMove);
    view.addEventListener("pointerup", onUp);
    view.addEventListener("pointercancel", onUp);
  });
}

/**
 * The card's rect after the sides named in `side` (some of n, s, e, w) are
 * dragged by (dx, dy). It never gets smaller than MIN_CARD: the side across
 * stays where it is.
 */
export function resizedRect(c, side, dx, dy, limits = {}, scale = 1) {
  // The stack's own limits (WIN-20), and never under MIN_CARD, so the
  // window can still be taken hold of; the maximum wins over a larger
  // minimum, as in the engine.
  const fit = (size, least, min, max) => Math.max(least, Math.min(max ?? Infinity, Math.max(min ?? 0, size)));
  const w = (size) => fit(size, MIN_CARD.width, limits.minWidth, limits.maxWidth);
  const h = (size) => fit(size, MIN_CARD.height, limits.minHeight, limits.maxHeight);
  // The pointer moves in page pixels; a scaled window's size is in its
  // stack's units, its place in the page's (WIN-32).
  let { left, top, width, height } = c;
  if (side.includes("e")) width = w(Math.round(c.width + dx / scale));
  if (side.includes("s")) height = h(Math.round(c.height + dy / scale));
  if (side.includes("w")) {
    width = w(Math.round(c.width - dx / scale));
    left = Math.round(c.left + (c.width - width) * scale);
  }
  if (side.includes("n")) {
    height = h(Math.round(c.height - dy / scale));
    top = Math.round(c.top + (c.height - height) * scale);
  }
  return { left, top, width, height };
}

/** A menu button on a card: pulldown, popup, option, comboBox, or tabbed. */
function buildMenuButton(doc, el, d, events) {
  const pick = (path) => events.pick(d.ref, path);
  if (d.menuMode === "tabbed") {
    el.setAttribute("role", "tablist");
    for (const node of menuTree(d.menu)) {
      if (node.separator) continue;
      const tab = doc.createElement("button");
      tab.type = "button";
      tab.className = "xt-tab";
      tab.setAttribute("role", "tab");
      tab.setAttribute("aria-selected", String(node.line === d.menuHistory));
      tab.textContent = node.label;
      tab.disabled = !node.enabled;
      tab.addEventListener("click", () => pick(node.path));
      el.append(tab);
    }
    return;
  }
  el.classList.add(`xt-menumode-${d.menuMode}`);
  if (d.flatMenu) el.classList.add("xt-flat-menu");
  if (d.title) {
    const title = doc.createElement("span");
    title.className = "xt-menu-title";
    title.style.width = `${d.title.width}px`;
    title.textContent = d.title.text;
    el.classList.add("xt-titled");
    el.append(title);
  }
  if (d.menuMode === "combobox") return buildComboBox(doc, el, d, events);
  el.type = "button";
  el.disabled = !d.enabled;
  el.setAttribute("aria-haspopup", "menu");
  // A popup shows no arrow and opens where it was clicked; a cascade
  // points and opens to its right; a pulldown has a triangle pointing down
  // at its end, unless it is flat, like a menubar's title (MNU-49).
  // An option menu shows its setting, with arrows up and down (MNU-45).
  const option = d.menuMode === "option";
  if (option) {
    const label = doc.createElement("span");
    label.className = "xt-option-label";
    label.textContent = d.label;
    const arrows = doc.createElement("span");
    arrows.className = "xt-option-arrows";
    arrows.setAttribute("aria-hidden", "true");
    el.append(label, arrows);
  } else if (d.menuMode === "pulldown" && !d.flatMenu) {
    const label = doc.createElement("span");
    label.className = "xt-pulldown-label";
    label.textContent = d.label;
    const arrow = doc.createElement("span");
    arrow.className = "xt-pulldown-arrow";
    arrow.setAttribute("aria-hidden", "true");
    el.append(label, arrow);
  } else {
    // (Only option menus and combo boxes have a title.)
    el.textContent = `${d.label}${d.menuMode === "cascade" ? " \u25b8" : ""}`;
  }
  // Leaving a field that was typed in can redraw the card between the
  // press and the release, and a browser sends "click" only when both land
  // on the same element. The press is remembered by reference, as for a
  // field, and the new element opens the menu on the release.
  el.addEventListener("pointerdown", (e) => {
    if (e.button === 0) pressedMenu = { ref: d.ref, el };
  });
  el.addEventListener("pointerup", (e) => {
    const pressed = pressedMenu;
    pressedMenu = null;
    if (e.button === 0 && pressed?.ref === d.ref && pressed.el !== el && opensWith(1)) open(e, true);
  });
  // BTN-22: with the menuMouseButton 0 any button opens it. The keyboard's
  // click, which has no count, always does.
  const opensWith = (button) => d.enabled && [0, button].includes(d.menuMouseButton);
  el.addEventListener("click", (e) => {
    if (e.detail === 0 || opensWith(1)) open(e, e.detail > 0);
  });
  // A right click, or Control-click on a Mac; and the middle button.
  el.addEventListener("contextmenu", (e) => {
    if (!opensWith(3) || el.closest(".xt-editing")) return;
    e.preventDefault();
    open(e, true);
  });
  el.addEventListener("auxclick", (e) => {
    if (e.button === 1 && opensWith(2) && !el.closest(".xt-editing")) open(e, true);
  });
  function open(e, byMouse) {
    if (d.stackMenu) return events.send(d.ref, "xtOpenStackMenu");
    // The system's own, where the app has them (MNU-32): not cut to this
    // window, and as long as the screen, so menuLines has no part in it.
    const r = el.getBoundingClientRect();
    const [x, y] =
      d.menuMode === "cascade" ? [r.right, r.top] : d.menuMode === "popup" && byMouse ? [e.clientX, e.clientY] : [r.left, r.bottom + 2];
    // MNU-45: the item an option menu is set to, or the one
    // whose submenu holds it; else its first.
    const nodes = menuTree(d.menu);
    const at = option ? Math.max(0, nodes.findLastIndex((n) => !n.separator && n.line <= d.menuHistory)) : -1;
    if (option && events.systemPopup) {
      // A system menu's items are about 22 pixels high.
      if (events.systemPopup(doc, r.left, r.top + (r.height - 22) / 2, d.ref, d.menu, at + 1)) return;
    } else if (events.systemPopup?.(doc, x, y, d.ref, d.menu)) return;
    const place =
      d.menuMode === "cascade"
        ? "right"
        : d.menuMode === "popup" && byMouse
          ? { x: e.clientX, y: e.clientY }
          : null;
    const list = openMenu(doc, el, nodes, pick, false, place);
    limitLines(list, d.menuLines);
    if (option) placeOver(list, r, nodes[at]?.line);
  }
}

/**
 * MNU-45: an option menu opens over its button, with the item it is set to
 * where the button shows it, so that item is under the pointer, as
 * OpenXTalk's dictionary says of the menuHistory. Near an edge of the
 * window it goes as far as it can.
 */
function placeOver(list, button, line) {
  const view = list.ownerDocument.defaultView;
  const item = list.querySelector(`:scope > .xt-menu-item[data-line="${line}"]`);
  if (!view || !item) return;
  list.style.minWidth = `${button.width}px`;
  // Among many it is scrolled to the middle of those shown.
  list.scrollTop = item.offsetTop - (list.clientHeight - item.offsetHeight) / 2;
  const box = list.getBoundingClientRect();
  const row = item.getBoundingClientRect();
  const top = box.top + (button.top + button.height / 2) - (row.top + row.height / 2);
  list.style.top = `${Math.max(4, Math.min(top, view.innerHeight - 4 - box.height))}px`;
  if (!item.disabled) item.focus({ preventScroll: true });
}

/** BTN-13: a list shows as many items as menuLines, then it scrolls. */
function limitLines(list, lines) {
  const item = list?.querySelector(".xt-menu-item");
  if (!(lines > 0) || !item) return;
  list.style.maxHeight = `${lines * item.offsetHeight + (list.offsetHeight - list.clientHeight) + 8}px`;
  list.style.overflowY = "auto";
  scrollArrows(list);
}

/**
 * A combo box (MNU-43): a text field with a button at its right that opens
 * the list, so it looks and works unlike an option menu. The text is the
 * button's label. What typing does is its autoComplete (MNU-47); the
 * button, and the Down arrow, show all the items. As in OpenXTalk it gets a
 * field's messages (openField, closeField, keyDown, ...), and menuPick when
 * an item is chosen.
 */
function buildComboBox(doc, el, d, events) {
  const input = doc.createElement("input");
  input.type = "text";
  input.className = "xt-combo-text";
  input.value = d.label;
  input.disabled = !d.enabled;
  input.autocomplete = "off";
  input.spellcheck = false;
  input.setAttribute("role", "combobox");
  input.setAttribute("aria-label", d.name || "Combo box");
  input.setAttribute("aria-haspopup", "menu");
  const arrow = doc.createElement("button");
  arrow.type = "button";
  arrow.className = "xt-combo-arrow";
  arrow.tabIndex = -1;
  arrow.disabled = !d.enabled;
  arrow.setAttribute("aria-label", "Show the list");
  arrow.textContent = "\u25be";
  if (d.search) {
    el.classList.add("xt-search");
    if (!d.name) input.setAttribute("aria-label", "Search");
    if (d.searchIcon) el.append(searchIcon(doc, d.searchIcon));
    el.append(input, clearButton(doc, input));
    // A press beside the text, on the icon too, goes into the text.
    el.addEventListener("pointerdown", (e) => {
      if (e.target === input || e.target.closest?.(".xt-search-clear")) return;
      e.preventDefault();
      input.focus();
    });
  } else el.append(input, arrow);
  // The part is found by its reference (after a redraw, and by the Tab
  // key), so it hands on what is asked of a field to the text inside it.
  el.comboText = input;
  el.focus = () => input.focus();
  el.setSelectionRange = (...range) => input.setSelectionRange(...range);
  for (const name of ["value", "disabled", "selectionStart", "selectionEnd"]) {
    Object.defineProperty(el, name, { get: () => input[name], set: (value) => (input[name] = value) });
  }
  // The box as drawn now: the engine may have redrawn it since.
  const current = () => (el.isConnected ? el : doc.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`));
  const pick = (path) => {
    current()?.focus();
    events.pick(d.ref, path);
  };
  let leave = () => {};
  const show = (nodes, focus) => {
    if (!nodes.length) return closeOpenMenu?.();
    const box = current();
    if (!box) return;
    const list = openMenu(doc, box, nodes, pick, false, null, focus);
    list.style.minWidth = `${box.getBoundingClientRect().width}px`;
    limitLines(list, d.menuLines);
    // The list is part of the combo box: going into it doesn't leave the
    // field, but going elsewhere from it does.
    list.addEventListener("focusout", () =>
      setTimeout(() => {
        const at = doc.activeElement;
        if (!at?.closest?.(".xt-menu") && !current()?.contains(at)) leave();
      }, 0),
    );
    return list;
  };
  // This combo box's open list, and the item Return would choose there.
  const openList = () => (closeOpenMenu?.anchor?.dataset?.ref === d.ref ? closeOpenMenu.list : null);
  const matched = () => openList()?.querySelector(".xt-menu-match");
  // All of it, or a menuName's stack, which the library opens (MNU-28).
  const showAll = (focus) => (d.stackMenu ? events.send(d.ref, "xtOpenStackMenu") : show(menuTree(d.menu), focus));
  // The press closes an open list, so the click is told whether one was.
  let wasOpen = false;
  arrow.addEventListener("pointerdown", (e) => {
    e.preventDefault(); // the text keeps the focus
    wasOpen = closeOpenMenu?.anchor?.dataset?.ref === d.ref;
  });
  arrow.addEventListener("click", () => {
    if (wasOpen) closeOpenMenu?.();
    else showAll(false);
    wasOpen = false;
  });
  if (events.set) {
    input.addEventListener("input", (e) => {
      const does = (word) => d.autoComplete.includes(word);
      const typed = input.value.trim().toLowerCase();
      const starts = (n) => n.label.toLowerCase().startsWith(typed);
      const all = menuTree(d.menu);
      const nodes = typed ? all.filter((n) => !n.separator && (does("starts") ? starts(n) : n.label.toLowerCase().includes(typed))) : [];
      // The best match (MNU-46): the item typed in full, else the first
      // that starts with the text, else the first.
      const usable = nodes.filter((n) => n.enabled && !n.children.length);
      const best = usable.find((n) => n.label.toLowerCase() === typed) ?? usable.find(starts) ?? usable[0];
      // MNU-47: the rest of it is typed too, and selected, so the next key
      // replaces it. Not while deleting, which would put it right back.
      const length = input.value.length;
      const deleting = String(e.inputType ?? "").startsWith("delete");
      if (does("complete") && best && starts(best) && !deleting && input.selectionStart === length && input.value === input.value.trimStart()) {
        input.value += best.label.slice(length);
        input.setSelectionRange(length, input.value.length);
      }
      events.set(d.ref, "label", input.value);
      if (d.stackMenu) return;
      // With neither, typing leaves the list alone, as on a Mac.
      if (!does("filter") && !does("highlight")) return;
      if (!typed) return closeOpenMenu?.();
      const list = show(does("filter") ? nodes : all, false);
      if (!does("highlight")) return;
      const item = best && list?.querySelector(`.xt-menu-item[data-line="${best.line}"]`);
      item?.classList.add("xt-menu-match");
      item?.scrollIntoView?.({ block: "nearest" });
    });
  }
  input.addEventListener("keydown", (e) => {
    if (e.key === "Tab") return closeOpenMenu?.();
    if (e.key !== "ArrowDown" || e.shiftKey || e.ctrlKey || e.metaKey) return;
    // Down goes into the list: the one typing opened, or all of it.
    e.preventDefault();
    e.stopImmediatePropagation();
    // From the highlighted item it goes to the one after, if there is one.
    const items = [...(openList()?.querySelectorAll(".xt-menu-item:not(:disabled)") ?? [])];
    const match = matched();
    match?.classList.remove("xt-menu-match");
    const next = items[items.indexOf(match) + 1] ?? match;
    if (next) next.focus();
    else showAll(true);
  });
  leave = fieldMessages(input, d.ref, events, {
    property: "label",
    within: (to) => Boolean(openList()?.contains(to)),
    // Return chooses the highlighted item; with the list closed (Escape),
    // only one typed in full, whatever its case, so new text can stay.
    onReturn: () => {
      const match = matched();
      if (match) return match.click();
      closeOpenMenu?.();
      const typed = input.value.trim().toLowerCase();
      const item = menuTree(d.menu).find((n) => !n.separator && n.enabled && !n.children.length && n.label.toLowerCase() === typed);
      if (item) pick(item.path);
    },
  });
}

/** A search field's icon (SCH-2), in the button's text color. */
function searchIcon(doc, { path, viewBox }) {
  const NS = "http://www.w3.org/2000/svg";
  const svg = doc.createElementNS(NS, "svg");
  svg.setAttribute("class", "xt-search-icon");
  svg.setAttribute("viewBox", viewBox);
  svg.setAttribute("aria-hidden", "true");
  const shape = doc.createElementNS(NS, "path");
  shape.setAttribute("d", path);
  svg.append(shape);
  return svg;
}

/**
 * The button that empties a search field (SCH-3), shown while it has text.
 * It clears as the person would, so the script hears textChanged.
 */
function clearButton(doc, input) {
  const clear = doc.createElement("button");
  clear.type = "button";
  clear.className = "xt-search-clear";
  clear.tabIndex = -1;
  clear.disabled = input.disabled;
  clear.setAttribute("aria-label", "Clear");
  clear.textContent = "\u00d7";
  clear.hidden = !input.value;
  input.addEventListener("input", () => (clear.hidden = !input.value));
  clear.addEventListener("pointerdown", (e) => e.preventDefault()); // the text keeps the focus
  clear.addEventListener("click", () => {
    input.focus();
    input.value = "";
    input.dispatchEvent(new (doc.defaultView.InputEvent)("input", { bubbles: true, inputType: "deleteContentBackward" }));
  });
  return clear;
}

/** A window's menubar: its stack's menubar group, as a row of menus. */
function buildMenubar(doc, w, events) {
  const bar = doc.createElement("div");
  bar.className = "xt-menubar";
  bar.setAttribute("role", "menubar");
  for (const menu of w.menubar) {
    const title = doc.createElement("button");
    title.type = "button";
    title.className = "xt-menubar-item";
    title.setAttribute("role", "menuitem");
    title.setAttribute("aria-haspopup", "menu");
    title.textContent = menu.label;
    title.disabled = !menu.enabled;
    title.dataset.ref = menu.ref;
    title.menuItems = menu.items;
    title.addEventListener("click", async () => {
      // MNU-23: the menu gets mouseDown first, as in OpenXTalk, so a script
      // can fill it (the Windows menu, WIN-35). It opens with its items as
      // they are then, below its button as drawn now: the redraw after the
      // script may have made a new one.
      await events.send?.(menu.ref, "mouseDown");
      const now = [...doc.querySelectorAll(".xt-menubar-item")].find((b) => b.dataset.ref === menu.ref) ?? title;
      if (!now.isConnected) return;
      const r = now.getBoundingClientRect();
      if (events.systemPopup?.(doc, r.left, r.bottom, menu.ref, now.menuItems)) return;
      openMenu(doc, now, menuTree(now.menuItems), (path) => events.pick(menu.ref, path));
    });
    bar.append(title);
  }
  return bar;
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
    const [sx0, sy0] = [start.screenX, start.screenY];
    const onMove = (e) => {
      if (events.dragWindow) {
        // In a system window of its own, which moves under the pointer.
        [dx, dy] = [e.screenX - sx0, e.screenY - sy0];
        return events.dragWindow(w.ref, dx, dy);
      }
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
        if (events.dragWindow) events.dragWindow(w.ref, dx, dy, true);
        else events.move(w.ref, `${c.left + dx},${c.top + dy},${c.left + dx + c.width},${c.top + dy + c.height}`);
        // MNU-29: a menu dragged off by its strip stays, as a palette.
        if (w.tearOff) events.send(w.ref, "xtTearOffMenu");
      }
    };
    bar.addEventListener("pointermove", onMove);
    bar.addEventListener("pointerup", onUp);
  });
}

/**
 * The menu item a keyboard shortcut chooses (MNU-13): Command (on macOS) or
 * Control plus `key` picks the enabled item with that shortcut letter in
 * the front window's menubar, or else the screen's (MNU-16). `typing`: text
 * has the focus, and the browser's own editing keys stay with it, as the
 * screen's Edit menu is for objects then. Returns `{ ref, choice }` for the
 * engine's chooseMenuItem, or null when no item has it.
 * MNU-41: `held` is the keys held, as a key event has them (`metaKey`,
 * `ctrlKey`, `altKey`, `shiftKey`), and an item matches only with exactly
 * its modifiers; without it, Command (or Control) alone.
 */
export function findShortcut(view, key, typing = false, held = null, mac = isMacPlatform()) {
  // MNU-42: a character, or a named key as `shortcutKey` gives it.
  if (typeof key !== "string" || !key) return null;
  const wanted = key.toLowerCase();
  const keys = held ? heldModifiers(held, mac) : "command";
  const front = describeWindows(view).filter((w) => !w.iconic && w.top);
  const screen = typing && "xcvaz".includes(wanted) ? [] : describeMenus(view?.menubar);
  const menus = [...front.flatMap((w) => w.menubar), ...screen];
  const find = (keys) => {
    for (const menu of menus) {
      const item = menu.items.find(
        (i) =>
          i.enabled &&
          !i.separator &&
          i.shortcut &&
          i.shortcut.toLowerCase() === wanted &&
          itemModifiers(i.modifiers, mac) === keys,
      );
      if (item) return { ref: menu.ref, choice: String(item.line) };
    }
    return null;
  };
  // On a Mac, Control without Command still chooses a Command item when no
  // item asks for Control, as it did before MNU-41.
  const asCommand = mac && held?.ctrlKey && !held?.metaKey ? keys.replace("control", "command") : null;
  return find(keys) ?? (asCommand ? find(asCommand) : null);
}

/** The Mac's glyphs for OXT's named keys in a menu (MNU-42). */
const MAC_KEY_GLYPHS = {
  left: "\u2190", up: "\u2191", right: "\u2192", down: "\u2193",
  backspace: "\u232b", delete: "\u2326", tab: "\u21e5", return: "\u21a9",
  enter: "\u2324", home: "\u2196", end: "\u2198", escape: "\u238b",
  pgup: "\u21de", pgdown: "\u21df",
};

/** A key event's browser names, as OXT names its keys (MNU-42). */
const BROWSER_KEYS = {
  arrowleft: "left", arrowup: "up", arrowright: "right", arrowdown: "down",
  backspace: "backspace", delete: "delete", tab: "tab", " ": "space",
  home: "home", end: "end", escape: "escape", pageup: "pgup", pagedown: "pgdown", insert: "insert",
};

/**
 * MNU-42: the key a key event is, as a menu shortcut names it, in lower
 * case: a named key (`f5`, `left`, `pgdown`; `enter` is the keypad's,
 * `return` the main one), or else the character, or null.
 */
export function shortcutKey(e) {
  const key = String(e?.key ?? "");
  if (/^F([1-9]|1[0-5])$/.test(key)) return key.toLowerCase();
  if (key === "Enter") return e.code === "NumpadEnter" ? "enter" : "return";
  const named = BROWSER_KEYS[key.toLowerCase()];
  if (named) return named;
  return [...key].length === 1 ? key.toLowerCase() : null;
}

/** Whether a shortcut's key is one of OXT's named keys, not a character. */
export function isNamedKey(key) {
  return typeof key === "string" && [...key].length > 1;
}

export function isMacPlatform() {
  return /Mac|iPhone|iPad/.test(globalThis.navigator?.platform ?? "");
}

/**
 * MNU-41: the keys held, as an item's modifiers name them, sorted: on a Mac
 * Command is the Command key and Control the Control key; elsewhere both
 * are the Control key, and Option is Alt.
 */
function heldModifiers(held, mac) {
  const keys = [];
  if (mac ? held.metaKey : held.ctrlKey) keys.push("command");
  if (mac && held.ctrlKey) keys.push("control");
  if (held.altKey) keys.push("option");
  if (held.shiftKey) keys.push("shift");
  return keys.join(",");
}

/** An item's modifiers as `heldModifiers` gives them (Control is Command off a Mac). */
function itemModifiers(modifiers, mac) {
  const keys = new Set(modifiers.map((m) => (!mac && m === "control" ? "command" : m)));
  return ["command", "control", "option", "shift"].filter((m) => keys.has(m)).join(",");
}

/**
 * How a menu shows a shortcut (MNU-41): the Mac's symbols, Control, Option,
 * Shift, then Command, before the key; elsewhere `Ctrl+Alt+Shift+Z`.
 */
export function shortcutText(key, modifiers = ["command"], mac = isMacPlatform()) {
  if (!key) return "";
  const has = (m) => modifiers.includes(m);
  if (mac) {
    // MNU-42: a named key as the Mac's glyph for it, as OXT shows it.
    key = MAC_KEY_GLYPHS[key.toLowerCase()] ?? key;
    return `${has("control") ? "\u2303" : ""}${has("option") ? "\u2325" : ""}${has("shift") ? "\u21e7" : ""}${has("command") ? "\u2318" : ""}${key}`;
  }
  const names = [];
  if (has("command") || has("control")) names.push("Ctrl");
  if (has("option")) names.push("Alt");
  if (has("shift")) names.push("Shift");
  return [...names, key].join("+");
}

/**
 * MetaCard's and OpenXTalk's flat shadow (PRT-18): a button or field whose
 * shadow is on (or whose style is shadow, which is the same) has a solid
 * copy behind it, shadowOffset pixels down and right (up and left when
 * negative), in its shadowColor (black unless set). Both are inside its
 * rect, so the control itself is that much smaller, as in OXT-Beyond
 * (PRT-21, maintainer, 2026-12-20).
 */
function dropShadow(d, props, c, style) {
  if (!isTrue(props.shadow) && style !== "shadow") return;
  const set = Number(props.shadowoffset);
  const { left, top, width, height } = d.box;
  // However large the offset, some of the control is left to see.
  const side = Math.max(0, Math.min(width, height));
  const most = Math.max(0, side - Math.min(4, Math.ceil(side / 2)));
  const off = Math.max(-most, Math.min(most, props.shadowoffset !== undefined && Number.isFinite(set) ? set : 4));
  if (off === 0) return;
  d.shadowOffset = off;
  const before = Math.max(0, -off);
  d.box = { left: left + before, top: top + before, width: width - Math.abs(off), height: height - Math.abs(off) };
  d.style.boxShadow = `${off}px ${off}px 0 ${c.shadowcolor || "#000000"}`;
}

/**
 * A part's graphic effects (FX-4) as an SVG filter: its region, as
 * fractions of the part's box, and its steps, each `[tag, attributes]`;
 * null when it has none. The filter works on the part's drawn pixels, so
 * shadows and glows follow an oval's or a picture's outline, not its box.
 * Layered as OpenXTalk and paint programs do, from the bottom: the drop
 * shadow, the outer glow, the part, then over it the color overlay, the
 * inner glow and the inner shadow.
 *
 * What the settings mean here: `size` is the blur's reach in pixels (a
 * Gaussian blur of half that), `spread` (0 to 255) the share of the size
 * that stays solid, `opacity` 0 to 255, `angle` in degrees clockwise from
 * the right with y down (observed in OXT-Beyond, 2026-12-17), `knockout`
 * hides the drop shadow behind the part's see-through pixels. The filter
 * kind (gaussian, box passes) and a glow's `range` change nothing here.
 */
export function effectsFilter(props, box) {
  const effect = (name) => (props[name] && typeof props[name] === "object" ? props[name] : null);
  const fx = {
    drop: effect("dropshadow"),
    inner: effect("innershadow"),
    outer: effect("outerglow"),
    glow: effect("innerglow"),
    overlay: effect("coloroverlay"),
  };
  if (!Object.values(fx).some(Boolean)) return null;
  const num = (v, fallback) => (Number.isFinite(Number(v)) && v !== "" && v !== undefined ? Number(v) : fallback);
  const color = (e) => {
    const [r, g, b] = String(e.color ?? "0,0,0").split(",").map((n) => num(n, 0));
    return `rgb(${r},${g},${b})`;
  };
  const opacity = (e) => String(Math.min(Math.max(num(e.opacity, 191), 0), 255) / 255);
  const steps = [];
  const step = (tag, attrs) => steps.push([tag, attrs]);
  // The shape's alpha blurred by the size; the spread then makes the
  // blur's inner part solid, by raising its alpha (a grown shape would
  // follow a square brush and turn an oval's glow square).
  const soft = (e, input, name) => {
    const size = Math.max(num(e.size, 5), 0);
    const spread = Math.min(Math.max(num(e.spread, 0), 0), 255) / 255;
    step("feGaussianBlur", { in: input, stdDeviation: String(size / 2), result: `${name}-soft` });
    if (spread > 0) {
      const slope = spread >= 1 ? 255 : 1 / (1 - spread);
      step("feComponentTransfer", { in: `${name}-soft`, result: `${name}-spread`, children: [["feFuncA", { type: "linear", slope: String(slope) }]] });
      return `${name}-spread`;
    }
    return `${name}-soft`;
  };
  const offset = (e) => {
    const distance = num(e.distance, 5);
    const angle = (num(e.angle, 60) * Math.PI) / 180;
    const round = (n) => Math.round(n * 1000) / 1000;
    return [round(distance * Math.cos(angle)), round(distance * Math.sin(angle))];
  };
  // A color laid over an alpha mask.
  const paint = (e, mask, name) => {
    step("feFlood", { "flood-color": color(e), "flood-opacity": opacity(e), result: `${name}-color` });
    step("feComposite", { in: `${name}-color`, in2: mask, operator: "in", result: name });
  };
  const blend = (e) => {
    const mode = String(e.blendmode ?? "normal").toLowerCase();
    return mode === "multiply" ? "multiply" : mode === "colordodge" ? "color-dodge" : "normal";
  };
  let reach = 0;
  const below = [];
  if (fx.drop) {
    const [dx, dy] = offset(fx.drop);
    const blurred = soft(fx.drop, "SourceAlpha", "drop");
    step("feOffset", { in: blurred, dx: String(dx), dy: String(dy), result: "drop-moved" });
    paint(fx.drop, "drop-moved", "drop");
    if (String(fx.drop.knockout ?? "true") !== "false") {
      step("feComposite", { in: "drop", in2: "SourceAlpha", operator: "out", result: "drop" });
    }
    below.push("drop");
    reach = Math.max(reach, Math.abs(dx) + Math.abs(dy) + num(fx.drop.size, 5) * 2);
  }
  if (fx.outer) {
    paint(fx.outer, soft(fx.outer, "SourceAlpha", "outer"), "outer");
    below.push("outer");
    reach = Math.max(reach, num(fx.outer.size, 5) * 2);
  }
  let shown = "SourceGraphic";
  // Laid over the part, kept within its pixels.
  const over = (e, layer) => {
    step("feComposite", { in: layer, in2: "SourceAlpha", operator: "in", result: `${layer}-in` });
    step("feBlend", { in: `${layer}-in`, in2: shown, mode: blend(e), result: `${layer}-on` });
    shown = `${layer}-on`;
  };
  if (fx.overlay) {
    paint(fx.overlay, "SourceAlpha", "overlay");
    over(fx.overlay, "overlay");
  }
  // What lies outside the part, for the inner effects to come in from.
  const outside = () => {
    if (!steps.some(([, a]) => a.result === "outside")) {
      step("feComponentTransfer", { in: "SourceAlpha", result: "outside", children: [["feFuncA", { type: "table", tableValues: "1 0" }]] });
    }
    return "outside";
  };
  if (fx.glow) {
    const center = String(fx.glow.source ?? "edge").toLowerCase() === "center";
    paint(fx.glow, soft(fx.glow, center ? "SourceAlpha" : outside(), "glow"), "glow");
    over(fx.glow, "glow");
  }
  if (fx.inner) {
    const [dx, dy] = offset(fx.inner);
    const blurred = soft(fx.inner, outside(), "inner");
    step("feOffset", { in: blurred, dx: String(dx), dy: String(dy), result: "inner-moved" });
    paint(fx.inner, "inner-moved", "inner");
    over(fx.inner, "inner");
  }
  step("feMerge", { children: [...below.reverse(), shown].map((name) => ["feMergeNode", { in: name }]) });
  const w = Math.max(box.width, 1);
  const h = Math.max(box.height, 1);
  const m = reach + 2;
  return { x: -m / w, y: -m / h, width: 1 + (2 * m) / w, height: 1 + (2 * m) / h, steps };
}

/**
 * The filter `effectsFilter` describes, for the part `el` draws. The
 * filters are kept in one hidden SVG for the page, not in the part, where
 * a field's text would hold it; each part has one, named after its
 * reference and replaced when the part is drawn again.
 */
function addEffects(doc, el, ref, effects) {
  const NS = "http://www.w3.org/2000/svg";
  let svg = doc.getElementById("xt-effects");
  if (!svg) {
    svg = doc.createElementNS(NS, "svg");
    svg.setAttribute("id", "xt-effects");
    svg.setAttribute("aria-hidden", "true");
    svg.setAttribute("width", "0");
    svg.setAttribute("height", "0");
    svg.style.position = "absolute";
    (doc.body ?? doc.documentElement).append(svg);
  }
  const id = `xt-effects-${String(ref).replace(/[^A-Za-z0-9]+/g, "-")}`;
  doc.getElementById(id)?.remove();
  const filter = doc.createElementNS(NS, "filter");
  filter.setAttribute("id", id);
  filter.setAttribute("color-interpolation-filters", "sRGB");
  for (const key of ["x", "y", "width", "height"]) filter.setAttribute(key, String(effects[key]));
  const add = (parent, [tag, attrs]) => {
    const node = doc.createElementNS(NS, tag);
    for (const [key, value] of Object.entries(attrs)) {
      if (key === "children") value.forEach((child) => add(node, child));
      else node.setAttribute(key, value);
    }
    parent.append(node);
  };
  effects.steps.forEach((s) => add(filter, s));
  svg.append(filter);
  el.style.filter = `url(#${id})`;
}

/**
 * Where a gradient (GRD-5) is along its ramp at a point (x, y) in its own
 * axes: from is 0,0, to is 1 along x, via is 1 along y. As OXT-Beyond draws
 * each type (snapshots of a red to blue ramp, 2026-12-17).
 */
export function gradientAt(type, x, y) {
  const turn = () => {
    const a = Math.atan2(y, x) / (2 * Math.PI);
    return a - Math.floor(a);
  };
  switch (type) {
    case "radial":
      return Math.hypot(x, y);
    case "conical":
      return turn();
    case "diamond":
      return Math.max(Math.abs(x), Math.abs(y));
    case "spiral": {
      const t = Math.hypot(x, y) - turn();
      return t - Math.floor(t);
    }
    case "xy":
      return Math.abs(x * y);
    case "sqrtxy":
      return Math.sqrt(Math.abs(x * y));
    default:
      return x;
  }
}

/** A ramp's stops, by position: [position, r, g, b, a], a 0 to 255. */
export function rampStops(text) {
  const stops = String(text ?? "")
    .split("\n")
    .map((line) => line.split(",").map(Number))
    .filter((n) => n.length >= 4 && n.every(Number.isFinite))
    .map(([p, r, g, b, a = 255]) => [p, r, g, b, a]);
  stops.sort((s, t) => s[0] - t[0]);
  return stops.length ? stops : [[0, 255, 255, 255, 255], [1, 0, 0, 0, 0]];
}

/**
 * A gradient's pixels for a box of the card (GRD-5): `width` by `height`
 * RGBA bytes, each pixel's middle placed in the gradient's axes. repeat
 * runs the ramp that many times from `from` to `to`, mirror reverses every
 * other run, and wrap goes on repeating past the ends, which otherwise
 * keep the end colors.
 */
export function gradientPixels(g, box) {
  const width = Math.max(1, Math.round(box.width));
  const height = Math.max(1, Math.round(box.height));
  const data = new Uint8ClampedArray(width * height * 4);
  const { from: [fx, fy], to: [tx, ty], via: [vx, vy] } = gradientPoints(g, box);
  // The axes as columns of a matrix, and its inverse, which takes a point
  // of the card into the gradient's axes.
  const [ax, ay, bx, by] = [tx - fx, ty - fy, vx - fx, vy - fy];
  const det = ax * by - bx * ay || 1;
  const type = String(g.type ?? "linear").toLowerCase();
  const repeat = Math.max(1, Math.round(Number(g.repeat) || 1));
  const mirror = isTrue(g.mirror);
  const wrap = isTrue(g.wrap);
  const stops = rampStops(g.ramp);
  const color = (t) => {
    if (t <= stops[0][0]) return stops[0];
    for (let i = 1; i < stops.length; i++) {
      const [p1] = stops[i];
      if (t <= p1) {
        const [p0] = stops[i - 1];
        const f = p1 > p0 ? (t - p0) / (p1 - p0) : 1;
        return stops[i].map((v, k) => stops[i - 1][k] + (v - stops[i - 1][k]) * f);
      }
    }
    return stops.at(-1);
  };
  for (let j = 0; j < height; j++) {
    for (let i = 0; i < width; i++) {
      const px = box.left + i + 0.5 - fx;
      const py = box.top + j + 0.5 - fy;
      const x = (px * by - bx * py) / det;
      const y = (ax * py - px * ay) / det;
      let t = gradientAt(type, x, y);
      if (!wrap) t = Math.min(Math.max(t, 0), 1);
      const s = t * repeat;
      let run = Math.floor(s);
      let f = s - run;
      // The end of the last run is its end, not the start of another.
      if (!wrap && t >= 1) {
        run = repeat - 1;
        f = 1;
      }
      if (mirror && Math.abs(run) % 2 === 1) f = 1 - f;
      const [, r, gr, b, a] = color(f);
      const k = (j * width + i) * 4;
      data[k] = r;
      data[k + 1] = gr;
      data[k + 2] = b;
      data[k + 3] = a;
    }
  }
  return { width, height, data };
}

// Gradient pictures already made, by their settings and box: a part is
// drawn again on every change to its card.
const gradientImages = new Map();

/** A gradient as a picture's address for a box of the card (GRD-5). */
function gradientUrl(doc, g, box) {
  const key = JSON.stringify([g, box.left, box.top, box.width, box.height]);
  let url = gradientImages.get(key);
  if (url) return url;
  const { width, height, data } = gradientPixels(g, box);
  const canvas = doc.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext?.("2d");
  if (!context) return "";
  context.putImageData(new ImageData(data, width, height), 0, 0);
  url = canvas.toDataURL();
  if (gradientImages.size > 200) gradientImages.clear();
  gradientImages.set(key, url);
  return url;
}

/**
 * A part drawn as a box with gradients (GRD-5): the fill over its inside,
 * the line's gradient over its border, which keeps its corners' rounding.
 * Without a fill, a mask leaves the inside see-through.
 */
function layGradients(el, urls) {
  const picture = (url, clip) => `url("${url}") 0 0 / 100% 100% no-repeat border-box ${clip}`;
  const color = el.style.backgroundColor;
  const layers = [];
  if (urls.fill) layers.push(picture(urls.fill, urls.stroke ? "padding-box" : "border-box"));
  if (urls.stroke) {
    if (!urls.fill && color && color !== "transparent") layers.push(`linear-gradient(${color}, ${color}) border-box padding-box`);
    layers.push(picture(urls.stroke, "border-box"));
    el.style.borderColor = "transparent";
    if (!layers.some((l) => l.endsWith("padding-box"))) {
      el.style.mask = "linear-gradient(#000 0 0) padding-box exclude, linear-gradient(#000 0 0) border-box";
    }
  }
  if (layers.length) el.style.background = layers.join(", ");
  if (layers.length) applyTextFill(el.ownerDocument, el);
}

// Gradient pictures the browser has decoded, and the ones each part showed
// last (GRE-4).
const decodedGradients = new Set();
const shownGradients = new Map();

/**
 * Lay a part's gradients, without a blank frame when they change: a new
 * picture is decoded first, and until then the part keeps the one it
 * showed (a browser draws a picture it hasn't decoded yet a frame late,
 * which flickered while a ramp editor changed a gradient).
 */
function layGradientsSmoothly(doc, el, ref, urls) {
  const before = shownGradients.get(ref);
  const fresh = [urls.fill, urls.stroke].filter((u) => u && !decodedGradients.has(u));
  const Image = doc.defaultView?.Image;
  if (!fresh.length || !before || !Image) {
    layGradients(el, urls);
    shownGradients.set(ref, urls);
    for (const url of fresh) if (Image) decode(Image, url);
    return;
  }
  layGradients(el, before);
  Promise.all(fresh.map((url) => decode(Image, url))).then(() => {
    if (shownGradients.get(ref) !== before && shownGradients.get(ref) !== urls) return;
    shownGradients.set(ref, urls);
    if (el.isConnected) layGradients(el, urls);
  });
}

function decode(Image, url) {
  const img = new Image();
  img.src = url;
  return (img.decode?.() ?? Promise.resolve())
    .catch(() => {})
    .then(() => {
      if (decodedGradients.size > 200) decodedGradients.clear();
      decodedGradients.add(url);
    });
}

/** "r,g,b[,a]" as the piano keeps its colors, for CSS; null if it isn't. */
function pianoColor(text) {
  const n = String(text ?? "").split(",").map((v) => Number(v.trim()));
  if (n.length < 3 || n.length > 4 || n.some((v) => !Number.isFinite(v))) return null;
  return `rgba(${n[0]},${n[1]},${n[2]},${(n[3] ?? 255) / 255})`;
}

/** What the piano part keeps that its drawing needs (PNO-10). */
export function pianoOf(props, colors) {
  const octave = (v, other) => (Number.isInteger(Number(v)) && v !== "" ? Number(v) : other);
  const low = octave(props.lowoctave, 1);
  const high = Math.max(low, octave(props.highoctave, 4));
  const keys = (text) => new Set(String(text ?? "").split(",").filter((k) => k !== "").map(Number));
  const colored = new Map();
  for (const line of String(props.xtpianocolors ?? "").split("\n")) {
    const [key, color] = line.trim().split(/\s+/);
    if (key && pianoColor(color)) colored.set(Number(key), pianoColor(color));
  }
  const border = Number(props.xtpianoborderwidth);
  return {
    low,
    high,
    lit: keys(props.xtpianohilited),
    colored,
    naturals: pianoColor(props.naturalscolor) ?? "#fff",
    accidentals: pianoColor(props.accidentalscolor) ?? "#000",
    litColor: pianoColor(props.clickedhilitecolor) ?? colors.hilitecolor ?? "rgba(100,95,244,0.5)",
    // The widget's outline is black until its borderColor is set.
    line: props.bordercolor ? (colors.bordercolor ?? "#000") : "#000",
    lineWidth: props.xtpianoborderwidth !== undefined && props.xtpianoborderwidth !== "" && Number.isFinite(border) ? border : 0.5,
  };
}

/** The keys of the octaves shown, as the widget lays them out: seven white
 *  keys an octave, and five black ones 0.646 as high, each a twelfth of an
 *  octave wide, at the 2nd, 4th, 7th, 9th, and 11th twelfths (PNO-10).
 *  Each is { key, x, y, width, height, black }, the black ones last, as
 *  they are drawn over the white. */
export function pianoKeys(piano, width, height) {
  const inset = piano.lineWidth / 2;
  const w = Math.max(1, width - piano.lineWidth);
  const h = Math.max(1, height - piano.lineWidth);
  const octaves = piano.high - piano.low + 1;
  const span = w / octaves;
  const white = [];
  const black = [];
  for (let o = 0; o < octaves; o++) {
    const base = (piano.low + o + 1) * 12;
    const left = inset + o * span;
    [0, 2, 4, 5, 7, 9, 11].forEach((step, i) => white.push({ key: base + step, x: left + (i * span) / 7, y: inset, width: span / 7, height: h, black: false }));
    [1, 3, 6, 8, 10].forEach((step) => black.push({ key: base + step, x: left + (step * span) / 12, y: inset, width: span / 12, height: h * 0.64615384615385, black: true }));
  }
  return [...white, ...black];
}

/** The key at a point in the piano, or -1: a black key first, as it lies
 *  over the white ones; keys past 127 (G9) are no keys. */
export function pianoKeyAt(keys, x, y) {
  for (let i = keys.length - 1; i >= 0; i--) {
    const k = keys[i];
    if (x >= k.x && x < k.x + k.width && y >= k.y && y < k.y + k.height) return k.key <= 127 ? k.key : -1;
  }
  return -1;
}

/**
 * The piano (PNO-10): each key filled with the clicked highlight color
 * while lit, else its own color from colorNotes, else the naturals' or
 * accidentals' color, and outlined in the borderColor; its bottom corners
 * are rounded. Keys past 127 are drawn faint, and can't be pressed.
 *
 * The mouse (PNO-9): a press on a key tells the engine xtPianoPress with
 * its number; dragging to another key tells it to press that one (which
 * lets go of the last), and off the keys xtPianoRelease; letting go tells
 * it xtPianoRelease. The engine hears only when the key changes, never for
 * every move, and does the rest: chords, locked keys, noteOn and noteOff.
 */
function buildPiano(doc, el, d, events) {
  const NS = "http://www.w3.org/2000/svg";
  const { width: w, height: h } = d.box;
  const piano = d.piano;
  const keys = pianoKeys(piano, w, h);
  const svg = doc.createElementNS(NS, "svg");
  svg.setAttribute("class", "xt-piano");
  svg.setAttribute("width", String(w));
  svg.setAttribute("height", String(h));
  svg.style.display = "block";
  el.append(svg);
  for (const k of keys) {
    const r = Math.min(k.width * (k.black ? 0.2 : 0.16), k.height / 4);
    const path = doc.createElementNS(NS, "path");
    const { x, y, width: kw, height: kh } = k;
    path.setAttribute("d", `M${x},${y}h${kw}v${kh - r}q0,${r} ${-r},${r}h${-(kw - 2 * r)}q${-r},0 ${-r},${-r}z`);
    const fill = piano.lit.has(k.key) ? piano.litColor : (piano.colored.get(k.key) ?? (k.black ? piano.accidentals : piano.naturals));
    path.setAttribute("fill", fill);
    path.setAttribute("stroke", piano.line);
    path.setAttribute("stroke-width", String(piano.lineWidth));
    if (k.key > 127) path.setAttribute("opacity", "0.35");
    path.dataset.key = String(k.key);
    svg.append(path);
  }
  el.classList.add("xt-piano-part");
  el.addEventListener("pointerdown", (start) => {
    if (start.button !== 0) return;
    const keyAt = (e) => {
      // The part may have been drawn again since the press.
      const shown = el.isConnected ? el : (el.ownerDocument.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`) ?? el);
      const box = shown.getBoundingClientRect();
      const z = box.width / w || 1;
      return pianoKeyAt(keys, (e.clientX - box.left) / z, (e.clientY - box.top) / z);
    };
    let down = keyAt(start);
    if (down < 0) return;
    events.change(d.ref, [], [["xtPianoPress", [String(down)]]]);
    const view = start.view ?? globalThis;
    const onMove = (e) => {
      const now = keyAt(e);
      if (now === down) return;
      down = now;
      events.change(d.ref, [], [now < 0 ? ["xtPianoRelease"] : ["xtPianoPress", [String(now)]]]);
    };
    const onUp = () => {
      view.removeEventListener("pointermove", onMove, true);
      view.removeEventListener("pointerup", onUp, true);
      view.removeEventListener("pointercancel", onUp, true);
      if (down >= 0) events.change(d.ref, [], [["xtPianoRelease"]]);
      down = -1;
    };
    view.addEventListener("pointermove", onMove, true);
    view.addEventListener("pointerup", onUp, true);
    view.addEventListener("pointercancel", onUp, true);
  });
}

/** A ramp editor's stops, in their order: [offset, r, g, b, a]. */
export function parseRampStops(text) {
  return String(text ?? "")
    .split("\n")
    .map((line) => line.split(",").map(Number))
    .filter((n) => n.length >= 4 && n.every(Number.isFinite))
    .map(([o, r, g, b, a = 255]) => [o, r, g, b, a]);
}

/** Stops as gradientStops are written: offset,red,green,blue,alpha. */
export function writeRampStops(stops) {
  const round = (n) => String(Math.round(n * 1000) / 1000);
  return stops.map(([o, r, g, b, a]) => [round(o), ...[r, g, b, a].map((v) => String(Math.round(v)))].join(",")).join("\n");
}

/** The color a ramp has at an offset, between the stops around it. */
export function rampColorAt(stops, offset) {
  const sorted = [...stops].sort((s, t) => s[0] - t[0]);
  if (!sorted.length) return [0, 255, 255, 255, 255];
  if (offset <= sorted[0][0]) return [offset, ...sorted[0].slice(1)];
  for (let i = 1; i < sorted.length; i++) {
    const [o1] = sorted[i];
    if (offset <= o1) {
      const [o0] = sorted[i - 1];
      const f = o1 > o0 ? (offset - o0) / (o1 - o0) : 1;
      return [offset, ...sorted[i].slice(1).map((v, k) => Math.round(sorted[i - 1][k + 1] + (v - sorted[i - 1][k + 1]) * f))];
    }
  }
  return [offset, ...sorted.at(-1).slice(1)];
}

/**
 * The Gradient Ramp Editor stand-in (GRE-4), drawn as OXT draws the widget
 * (snapshots, OXT-Beyond 2026-12-17): a ruler from 0 to 100 with a number
 * every 5 and a tick at each, the gradient over a checkerboard between a
 * ruler above and one below when there is room, and under it each stop as
 * a pointer and a square of its color; the chosen one is outlined in blue
 * and marked at the top too.
 *
 * The mouse, libreXTalk's own (OXT's wasn't observed): a press on a stop
 * chooses it (selectedStopChanged, sent on release); dragging it moves it, and dragging it
 * well below the editor takes it away if more than two are left; a press
 * anywhere else adds a stop of the ramp's color there and chooses it. A
 * change sets the gradientStops, then sends gradientStopsChanged.
 */
function buildRamp(doc, el, d, events) {
  const NS = "http://www.w3.org/2000/svg";
  const { width: w, height: h } = d.box;
  const inset = 9;
  const span = Math.max(1, w - 2 * inset);
  const xOf = (offset) => inset + offset * span;
  let stops = d.ramp.stops.map((s) => [...s]);
  let selected = d.ramp.selected;
  const svg = doc.createElementNS(NS, "svg");
  svg.setAttribute("class", "xt-ramp");
  svg.setAttribute("width", String(w));
  svg.setAttribute("height", String(h));
  el.append(svg);
  el.classList.add("xt-ramp-editor");
  const add = (parent, tag, attrs, text) => {
    const node = doc.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
    if (text !== undefined) node.textContent = text;
    parent.append(node);
    return node;
  };
  const rgba = ([, r, g, b, a]) => `rgba(${r},${g},${b},${a / 255})`;
  const ruler = (top, labelsAbove) => {
    for (let n = 0; n <= 100; n++) {
      const x = xOf(n / 100) + 0.5;
      const major = n % 5 === 0;
      add(svg, "line", { x1: x, x2: x, y1: top + (major ? 0 : 4), y2: top + 8, stroke: "#999", "stroke-width": 1 });
      if (major) add(svg, "text", { x, y: labelsAbove ? top - 3 : top + 17, "text-anchor": "middle", "font-size": 9, fill: "#888", "font-family": "sans-serif" }, String(n));
    }
  };
  // What doesn't change while the stops move is made once: the rulers, the
  // checkerboard, and the gradient's element, whose stops are replaced. Made
  // again on each move, with new ids, they flickered (GRE-4).
  const markersTop = h - 18;
  const roomy = h >= 70;
  ruler(12, true);
  let ramp = null;
  if (roomy) {
    const top = 21;
    const bottom = h - 38;
    const defs = add(svg, "defs", {});
    const id = `xt-ramp-${++gradientPatterns}`;
    const check = add(defs, "pattern", { id: `${id}-check`, width: 8, height: 8, patternUnits: "userSpaceOnUse" });
    add(check, "rect", { width: 8, height: 8, fill: "#fff" });
    add(check, "rect", { width: 4, height: 4, fill: "#ccc" });
    add(check, "rect", { x: 4, y: 4, width: 4, height: 4, fill: "#ccc" });
    ramp = add(defs, "linearGradient", { id, x1: 0, x2: 1, y1: 0, y2: 0 });
    add(svg, "rect", { x: inset, y: top, width: span, height: bottom - top, fill: `url(#${id}-check)` });
    add(svg, "rect", { x: inset, y: top, width: span, height: bottom - top, fill: `url(#${id})` });
    ruler(bottom, false);
  }
  const markers = add(svg, "g", { class: "xt-ramp-stops" });
  let away = -1;
  const draw = () => {
    if (ramp) {
      ramp.replaceChildren();
      for (const s of [...stops].sort((a, b) => a[0] - b[0])) {
        add(ramp, "stop", { offset: Math.min(Math.max(s[0], 0), 1), "stop-color": `rgb(${s[1]},${s[2]},${s[3]})`, "stop-opacity": s[4] / 255 });
      }
    }
    markers.replaceChildren();
    stops.forEach((s, i) => {
      const x = xOf(s[0]);
      const chosen = i + 1 === selected;
      const g = add(markers, "g", { class: "xt-ramp-stop", "data-index": i + 1 });
      if (i === away) g.setAttribute("opacity", "0.3");
      add(g, "line", { x1: x, x2: x, y1: roomy ? h - 38 : 21, y2: markersTop, stroke: "#333" });
      add(g, "path", { d: `M${x},${markersTop}L${x + 5},${markersTop + 5}L${x - 5},${markersTop + 5}Z`, fill: "#fff", stroke: "#333" });
      add(g, "rect", { x: x - 5, y: h - 12, width: 10, height: 10, fill: rgba(s), stroke: chosen ? "#2f6fde" : "#000", "stroke-width": chosen ? 2 : 1 });
      if (chosen) add(g, "rect", { x: x - 5, y: 0, width: 10, height: 8, fill: rgba(s), stroke: "#2f6fde", "stroke-width": 2 });
    });
  };
  draw();
  // While dragging, drawn at most once a frame.
  let pending = false;
  const drawSoon = () => {
    if (pending) return;
    pending = true;
    (doc.defaultView?.requestAnimationFrame ?? setTimeout)(() => {
      pending = false;
      draw();
    });
  };
  // What changed goes to the engine in one job, so the screen is drawn
  // again once, after the handlers have answered (GRE-4).
  const tell = (stopsChanged, chosen) => {
    const props = [];
    const messages = [];
    if (chosen !== null) props.push(["selectedStop", String(chosen)]);
    if (stopsChanged) {
      props.push(["gradientStops", writeRampStops(stops)]);
      messages.push(["gradientStopsChanged"]);
    }
    if (chosen !== null) messages.push(["selectedStopChanged", [String(chosen)]]);
    if (props.length) events.change(d.ref, props, messages);
  };
  el.addEventListener("pointerdown", (start) => {
    if (start.button !== 0) return;
    const box = svg.getBoundingClientRect();
    const z = box.width / w || 1;
    const offsetAt = (clientX) => Math.min(Math.max((clientX - box.left) / z - inset, 0), span) / span;
    const x = (start.clientX - box.left) / z;
    const before = selected;
    // The stop under the press: its marker, or the nearest within 6 pixels.
    let index = stops.reduce((best, s, i) => (Math.abs(xOf(s[0]) - x) <= 6 && (best < 0 || Math.abs(xOf(s[0]) - x) < Math.abs(xOf(stops[best][0]) - x)) ? i : best), -1);
    if (index < 0) {
      // A new stop of the ramp's color there, chosen.
      stops.push(rampColorAt(stops, offsetAt(start.clientX)));
      selected = stops.length;
      draw();
      tell(true, selected);
      return;
    }
    selected = index + 1;
    draw();
    el.setPointerCapture?.(start.pointerId);
    const from = stops[index][0];
    const onMove = (e) => {
      stops[index][0] = offsetAt(e.clientX);
      away = stops.length > 2 && (e.clientY - box.bottom) / z > 24 ? index : -1;
      drawSoon();
    };
    const onUp = (e) => {
      el.removeEventListener("pointermove", onMove);
      el.removeEventListener("pointerup", onUp);
      el.removeEventListener("pointercancel", onUp);
      if (e.type !== "pointerup") {
        stops[index][0] = from;
        selected = before;
        away = -1;
        draw();
        return;
      }
      if (away === index) {
        stops.splice(index, 1);
        away = -1;
        selected = 0;
        draw();
        tell(true, 0);
        return;
      }
      draw();
      tell(stops[index][0] !== from, selected !== before ? selected : null);
    };
    el.addEventListener("pointermove", onMove);
    el.addEventListener("pointerup", onUp);
    el.addEventListener("pointercancel", onUp);
  });
}

/** The engine's menu items as plain objects with numbers and booleans. */
function menuItems(menu) {
  return (menu ? Object.values(menu) : []).map((i) => ({
    label: i.label ?? "",
    depth: Number(i.depth ?? 0),
    separator: isTrue(i.separator),
    enabled: isTrue(i.enabled),
    checked: i.checked === "" || i.checked === undefined ? null : isTrue(i.checked),
    radio: isTrue(i.radio),
    shortcut: i.shortcut ?? "",
    // MNU-41: the keys held with it; Command alone when the view doesn't say.
    modifiers: (i.modifiers ?? (i.shortcut ? "command" : "")).split(",").filter(Boolean),
    line: Number(i.line ?? 0),
    path: i.path ?? "",
  }));
}

/** Turn flat items with depths into a tree: each node has its `children`. */
export function menuTree(items) {
  const root = [];
  const stack = [{ depth: -1, children: root }];
  for (const item of items) {
    const node = { ...item, children: [] };
    while (stack.length > 1 && stack.at(-1).depth >= item.depth) stack.pop();
    stack.at(-1).children.push(node);
    stack.push(node);
  }
  return root;
}

// ----- menus on screen -------------------------------------------------------

let closeOpenMenu = null;

/** Close the submenu a menu opened, and those it opened in turn (FN-2). */
function closeSub(list) {
  const sub = list.xtSub;
  if (!sub) return;
  closeSub(sub);
  sub.remove();
  list.xtSub = null;
}

/**
 * Open a menu below `anchor` (or at the side, for a submenu). Choosing an
 * item calls `onPick(path)`. Only one menu tree is open at a time; Escape
 * or a click elsewhere closes it.
 */
/** Where the mouse was last pressed, for a menu that opens there (MNU-30). */
let lastPress = null;
const pressDocs = new WeakSet();
function notePresses(doc) {
  if (!doc?.addEventListener || pressDocs.has(doc)) return;
  pressDocs.add(doc);
  const note = (e) => (lastPress = { doc, x: e.clientX, y: e.clientY });
  doc.addEventListener("pointerdown", note, true);
  doc.addEventListener("contextmenu", note, true);
}

/**
 * `popup button` (MNU-30): open a button's menu at a point of its card, or
 * at the mouse. The card is looked for in `docs`, the documents stacks are
 * drawn in.
 */
export function popupMenu(docs, { ref, menu, card, x, y }, events) {
  const cards = docs.flatMap((d) => [...d.querySelectorAll(".xt-card")]);
  const cardEl = cards.find((c) => c.dataset.ref === card);
  let at = lastPress;
  if (x !== undefined && cardEl) {
    const r = cardEl.getBoundingClientRect();
    const [sx, sy] = (cardEl.dataset.scroll ?? "0,0").split(",").map(Number);
    const z = zoomOf(cardEl);
    at = { doc: cardEl.ownerDocument, x: r.left + (x - sx) * z, y: r.top + (y - sy) * z };
  }
  const doc = at?.doc.defaultView ? at.doc : (cardEl?.ownerDocument ?? docs[0]);
  // The system's own menu, where the app has them (MNU-32).
  if (events.systemPopup?.(doc, at?.x ?? 0, at?.y ?? 0, ref, menuItems(menu))) return;
  openMenu(doc, cardEl?.ownerDocument === doc ? cardEl : doc.body, menuTree(menuItems(menu)), (path) => events.pick(ref, path), false, at ?? { x: 0, y: 0 });
}

function openMenu(doc, anchor, nodes, onPick, side = false, place = null, focus = true) {
  if (!side) closeOpenMenu?.();
  const list = buildMenuList(doc, nodes, onPick);
  const r = anchor.getBoundingClientRect();
  // Where it opens (MNU-15): beside a submenu's item or a cascade button,
  // at the click for a popup, else below the button.
  let at = { left: `${r.left}px`, top: `${r.bottom + 2}px` };
  if (side || place === "right") at = { left: `${r.right - 2}px`, top: `${r.top - 4}px` };
  else if (place && typeof place === "object") at = { left: `${place.x}px`, top: `${place.y}px` };
  Object.assign(list.style, at);
  doc.body.append(list);
  // Where it may open: below this line, or above that one (MNU-38).
  const spans = side || place === "right"
    ? { below: r.top - 4, above: r.bottom + 4 }
    : place && typeof place === "object"
      ? { below: place.y, above: place.y }
      : { below: r.bottom + 2, above: r.top - 2 };
  keepMenuInside(list, spans);
  scrollArrows(list);
  if (side) return list;
  const close = () => {
    closeSub(list);
    list.remove();
    doc.removeEventListener("pointerdown", outside, true);
    doc.removeEventListener("keydown", keys, true);
    if (closeOpenMenu === close) closeOpenMenu = null;
  };
  const outside = (e) => {
    if (!e.target.closest?.(".xt-menu") && !(anchor === e.target || (anchor.dataset?.ref && e.target.closest?.(".xt-combo-arrow")?.parentNode.dataset.ref === anchor.dataset.ref))) close();
  };
  const keys = (e) => {
    if (e.key === "Escape") {
      close();
      // What opened it, as drawn now.
      const now = anchor.isConnected || !anchor.dataset?.ref ? anchor : doc.querySelector(`[data-ref="${CSS.escape(anchor.dataset.ref)}"]`);
      now?.focus?.();
    }
  };
  doc.addEventListener("pointerdown", outside, true);
  doc.addEventListener("keydown", keys, true);
  // What opened it, for a combo box's arrow and Down key (MNU-43).
  close.anchor = anchor;
  close.list = list;
  closeOpenMenu = close;
  if (focus) list.querySelector("[role^=menuitem]:not([aria-disabled=true])")?.focus();
  // The chosen item closes the whole menu tree.
  list.addEventListener("xt-picked", close);
  return list;
}

/**
 * Keep a menu inside the window (MNU-27), next to what opened it (MNU-38,
 * maintainer 2026-12-22: a scrolling menu opened far from its button).
 * `spans.below` is where it starts when it opens downward, `spans.above`
 * where it ends when it opens upward. It opens below if it fits there,
 * else above if it fits there, else on the side with more room, scrolling
 * within that room, so it always starts at its button or its click.
 */
function keepMenuInside(list, spans) {
  const view = list.ownerDocument.defaultView;
  if (!view || !list.getBoundingClientRect) return;
  const edge = 4;
  let r = list.getBoundingClientRect();
  const roomBelow = view.innerHeight - edge - spans.below;
  const roomAbove = spans.above - edge;
  const scrollTo = (room) => {
    Object.assign(list.style, { boxSizing: "border-box", maxHeight: `${Math.max(room, 40)}px`, overflowY: "auto" });
    r = list.getBoundingClientRect();
  };
  if (r.height <= roomBelow) {
    list.style.top = `${spans.below}px`;
  } else if (r.height <= roomAbove) {
    list.style.top = `${spans.above - r.height}px`;
  } else if (roomBelow >= roomAbove) {
    scrollTo(roomBelow);
    list.style.top = `${spans.below}px`;
  } else {
    scrollTo(roomAbove);
    list.style.top = `${spans.above - r.height}px`;
  }
  if (r.right > view.innerWidth - edge) list.style.left = `${Math.max(edge, view.innerWidth - edge - r.width)}px`;
}

/**
 * A menu with more items than it can show gets an arrow at the edge there
 * are more past, which scrolls it while the mouse is on it (MNU-33). Some
 * systems hide the scroll bar, so nothing else says there are more.
 */
function scrollArrows(list) {
  const view = list.ownerDocument.defaultView;
  if (!view?.requestAnimationFrame || list.xtArrows || list.scrollHeight <= list.clientHeight + 1) return;
  const arrow = (side, text, step) => {
    const el = list.ownerDocument.createElement("div");
    el.className = `xt-menu-more xt-menu-more-${side}`;
    el.setAttribute("aria-hidden", "true");
    const face = list.ownerDocument.createElement("div");
    face.textContent = text;
    el.append(face);
    let over = false;
    // About 12 items a second, however often the screen is drawn.
    const scroll = (last) => (now) => {
      if (!over || !list.isConnected) return;
      list.scrollTop += step * Math.max(1, Math.round((now - last) * 0.3));
      view.requestAnimationFrame(scroll(now));
    };
    const start = () => {
      if (over) return;
      over = true;
      view.requestAnimationFrame((now) => scroll(now)(now));
    };
    // When the mouse moves, not when an arrow comes up under one that is
    // still, as it does while the keys go through the menu.
    face.addEventListener("pointermove", start);
    face.addEventListener("pointerdown", start);
    for (const name of ["pointerleave", "pointercancel"]) face.addEventListener(name, () => (over = false));
    return { el, stop: () => (over = false) };
  };
  const up = arrow("up", "\u25b4", -1);
  const down = arrow("down", "\u25be", 1);
  list.xtArrows = true;
  list.classList.add("xt-menu-scrolls");
  list.prepend(up.el);
  list.append(down.el);
  const show = () => {
    const more = { up: list.scrollTop > 1, down: list.scrollTop + list.clientHeight < list.scrollHeight - 1 };
    up.el.hidden = !more.up;
    down.el.hidden = !more.down;
    // A hidden arrow hears no pointerleave.
    if (!more.up) up.stop();
    if (!more.down) down.stop();
  };
  list.addEventListener("scroll", () => {
    closeSub(list); // its item has moved away
    show();
  });
  show();
}

function buildMenuList(doc, nodes, onPick) {
  const list = doc.createElement("div");
  list.className = "xt-menu";
  list.setAttribute("role", "menu");
  const mac = /Mac|iPhone|iPad/.test(globalThis.navigator?.platform ?? "");
  for (const node of nodes) {
    if (node.separator) {
      const sep = doc.createElement("div");
      sep.className = "xt-menu-separator";
      sep.setAttribute("role", "separator");
      list.append(sep);
      continue;
    }
    const item = doc.createElement("button");
    item.type = "button";
    item.className = "xt-menu-item";
    item.dataset.line = node.line;
    item.setAttribute("role", node.checked === null ? "menuitem" : node.radio ? "menuitemradio" : "menuitemcheckbox");
    if (node.checked !== null) item.setAttribute("aria-checked", String(node.checked));
    const mark = doc.createElement("span");
    mark.className = "xt-menu-mark";
    // MNU-36: `!r` puts a diamond before the item, `!c` a check.
    mark.textContent = node.checked ? (node.radio ? "\u25C6" : "\u2713") : "";
    const label = doc.createElement("span");
    label.className = "xt-menu-label";
    label.textContent = node.label;
    const extra = doc.createElement("span");
    extra.className = "xt-menu-shortcut";
    extra.textContent = node.children.length ? "\u25b8" : shortcutText(node.shortcut, node.modifiers, mac);
    item.append(mark, label, extra);
    if (!node.enabled) {
      item.setAttribute("aria-disabled", "true");
      item.disabled = true;
    } else if (node.children.length) {
      // A submenu opens beside its item, on hover or with the arrow key.
      let sub = null;
      const show = () => {
        if (!sub || !sub.isConnected) {
          // FN-2: a submenu goes beside its menu, not inside it, so a menu
          // that scrolls (menuLines, BTN-13) doesn't clip it. One open
          // submenu per menu; closing one closes those it opened.
          closeSub(list);
          sub = openMenu(doc, item, node.children, (path) => onPick(path), true);
          sub.addEventListener("xt-picked", () => list.dispatchEvent(new Event("xt-picked")));
          list.xtSub = sub;
        }
      };
      item.addEventListener("pointerenter", show);
      item.addEventListener("click", show);
      item.addEventListener("keydown", (e) => {
        if (e.key === "ArrowRight") {
          show();
          sub.querySelector("[role^=menuitem]:not([aria-disabled=true])")?.focus();
        }
      });
    } else {
      item.addEventListener("click", () => {
        list.dispatchEvent(new Event("xt-picked"));
        onPick(node.path);
      });
    }
    list.append(item);
  }
  // Up and down move between the items that can be chosen.
  list.addEventListener("keydown", (e) => {
    // Return chooses the item (MNU-43): the page sends Return outside a
    // field to the card as returnKey, which kept it from pressing the item.
    if (e.key === "Enter" && !e.repeat && doc.activeElement?.closest?.(".xt-menu") === list) {
      e.preventDefault();
      e.stopPropagation();
      return doc.activeElement.click();
    }
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const items = [...list.querySelectorAll(":scope > [role^=menuitem]:not([aria-disabled=true])")];
    const at = items.indexOf(doc.activeElement);
    const next = e.key === "ArrowDown" ? at + 1 : at - 1;
    items[(next + items.length) % items.length]?.focus();
  });
  return list;
}

/**
 * How strongly a part is drawn: its blendLevel (PRT-19), and half that when
 * it is disabled (DIS-1, maintainer, 2026-12-22), whatever its kind. A
 * group's controls are inside its element, so they are dimmed with it.
 */
export function partOpacity(d) {
  return (d.opacity ?? 1) * (d.enabled === false ? 0.5 : 1);
}

// TIP-2: the page shows tool tips itself, as a browser's own (an element's
// title) come after a delay nobody can set.
let toolTipDelay = 500;
const toolTipDocs = new WeakSet();

/** How long the mouse rests on a control before its tool tip, in
 *  milliseconds; 0 for no tool tips. */
export function setToolTipDelay(ms) {
  toolTipDelay = Number.isFinite(Number(ms)) ? Math.max(0, Number(ms)) : 500;
}

function watchToolTips(doc) {
  if (toolTipDocs.has(doc) || !doc.addEventListener) return;
  toolTipDocs.add(doc);
  let timer;
  let tip = null;
  let over = null;
  let at = null;
  const hide = () => {
    clearTimeout(timer);
    tip?.remove();
    tip = null;
  };
  const show = () => {
    // What is there now: it may have been drawn again meanwhile.
    const el = doc.elementFromPoint(at.x, at.y)?.closest("[data-tool-tip]");
    if (!el || el.dataset.toolTip !== over) return;
    tip = doc.createElement("div");
    tip.className = "xt-tool-tip";
    tip.setAttribute("role", "tooltip");
    tip.textContent = over;
    Object.assign(tip.style, {
      position: "fixed",
      zIndex: "2147483647",
      pointerEvents: "none",
      whiteSpace: "pre-line",
      maxWidth: "320px",
      padding: "2px 6px",
      font: "12px system-ui, sans-serif",
      color: "CanvasText",
      background: "Canvas",
      border: "1px solid GrayText",
      borderRadius: "3px",
      boxShadow: "0 1px 4px rgba(0, 0, 0, 0.3)",
    });
    doc.body.append(tip);
    // Below the pointer, or above it where there is no room.
    const view = doc.defaultView;
    const { width, height } = tip.getBoundingClientRect();
    tip.style.left = `${Math.max(4, Math.min(at.x + 8, view.innerWidth - width - 4))}px`;
    tip.style.top = `${at.y + 20 + height > view.innerHeight - 4 ? Math.max(4, at.y - height - 6) : at.y + 20}px`;
  };
  doc.addEventListener("pointermove", (e) => {
    const text = e.pointerType === "touch" ? null : (e.target.closest?.("[data-tool-tip]")?.dataset.toolTip ?? null);
    // One that shows stays while the mouse moves over the same control.
    if (tip && text === over) return;
    hide();
    over = text;
    at = { x: e.clientX, y: e.clientY };
    // The mouse has to be still for that long, so each move starts again.
    if (text && toolTipDelay > 0 && !e.buttons) timer = setTimeout(show, toolTipDelay);
  }, true);
  for (const type of ["pointerdown", "keydown", "wheel"]) doc.addEventListener(type, hide, { capture: true, passive: true });
  doc.documentElement?.addEventListener("pointerleave", hide);
}

function build(doc, d, events) {
  const el = doc.createElement(d.tag);
  el.className = `xt-part xt-${d.kind}`;
  el.dataset.ref = d.ref;
  if (d.source) sources.set(el, d.source);
  // Its name, for finding it (tests, styles); never shown.
  if (d.name) el.dataset.name = d.name;
  if (d.grabbed) el.dataset.grabbed = "true";
  if (d.toolTip) {
    el.dataset.toolTip = d.toolTip;
    el.setAttribute("aria-description", d.toolTip);
    watchToolTips(doc);
  }
  Object.assign(el.style, d.style, {
    left: `${d.box.left}px`,
    top: `${d.box.top}px`,
    width: `${d.box.width}px`,
    height: `${d.box.height}px`,
  });
  for (const [name, value] of Object.entries(d.vars ?? {})) el.style.setProperty(name, value);
  if (d.framed) el.classList.add("xt-framed");
  if (d.effects) addEffects(doc, el, d.ref, d.effects);
  const opacity = partOpacity(d);
  if (opacity !== 1) el.style.opacity = String(opacity);
  if (d.recolor) el.style.filter = [el.style.filter, d.recolor].filter(Boolean).join(" ");
  if (d.mix) {
    el.style.mixBlendMode = d.mix;
    el.classList.add("xt-mixes");
  }
  if (d.ramp) buildRamp(doc, el, d, events);
  if (d.piano) buildPiano(doc, el, d, events);
  // PAT-7, GRD-9: the text fill goes over the face, after its gradients.
  el.xtTextFill = d.textFill ?? null;
  if (d.gradients) {
    const { fill, stroke, box } = d.gradients;
    const urls = { fill: fill ? gradientUrl(doc, fill, box) : "", stroke: stroke ? gradientUrl(doc, stroke, box) : "" };
    // A copy: the description is kept (BKD-13).
    if (d.shape) d = { ...d, shape: { ...d.shape, gradientUrls: urls } };
    else layGradientsSmoothly(doc, el, d.ref, urls);
  }
  if (d.textFill && (!d.gradients || d.shape)) applyTextFill(doc, el);
  el.hidden = !d.visible;
  if (d.embed) {
    el.classList.add("xt-embed-slot");
    el.dataset.embed = JSON.stringify(d.embed);
  }
  mouseMessages(el, d.ref, events);
  dropMessages(el, d.ref, events);
  switch (d.kind) {
    case "button":
      if (d.menu) {
        buildMenuButton(doc, el, d, events);
        break;
      }
      if (d.input) {
        const input = doc.createElement("input");
        input.type = d.input;
        input.checked = d.checked;
        input.disabled = !d.enabled;
        if (d.hideBox) input.style.visibility = "hidden";
        el.append(input, doc.createTextNode(` ${d.label}`));
        // The engine owns the hilite, so the browser changes nothing (and a
        // click on the label isn't sent again to the box).
        el.addEventListener("click", (e) => e.preventDefault());
        // EVT-22: as a push button, from the release: text typed in a field
        // is taken as the press leaves it, and that redraw replaces the box.
        clickOnRelease(el, d.ref, async () => {
          if (!d.enabled) return;
          // Change it in the engine, then send the click.
          if (d.autoHilite) {
            const on = d.input === "radio" ? true : !d.checked;
            await events.set(d.ref, "hilite", on ? "true" : "false", true);
          }
          events.send(d.ref, "mouseUp");
        });
      } else {
        el.type = "button";
        if (d.icon) {
          // The icon above the label, as LiveCode draws one by default.
          el.classList.add("xt-has-icon");
          const icon = (src, cls) => {
            const img = doc.createElement("img");
            img.className = `xt-icon ${cls}`;
            img.src = src;
            img.alt = "";
            img.draggable = false;
            return img;
          };
          el.append(icon(d.icon, "xt-icon-main"));
          // ICN-4: one alone may take up the whole button, over its border.
          if (!d.label) {
            el.classList.add("xt-icon-only");
            el.style.setProperty("--xt-icon-over", el.style.borderWidth || "0px");
          }
          if (d.armedIcon) {
            el.classList.add("xt-has-armed");
            el.append(icon(d.armedIcon, "xt-icon-armed"));
          }
          if (d.label) {
            const label = doc.createElement("span");
            label.append(...withMnemonic(doc, d));
            el.append(label);
          }
        } else {
          el.append(...withMnemonic(doc, d));
        }
        el.disabled = !d.enabled;
        if (d.buttonStyle) el.classList.add(`xt-bstyle-${d.buttonStyle}`);
        if (d.defaultRing) el.classList.add("xt-default");
        else if (d.defaultFill) el.classList.add("xt-default-fill");
        if (d.bevel) el.classList.add("xt-bevel");
        if (d.pressed) el.classList.add("xt-hilite");
        if (d.keepFill) el.classList.add("xt-keep-fill");
        // autoHilite (true unless set false, as in LiveCode and HyperCard):
        // the button shows itself pressed while the mouse is down on it.
        // CSS does it, so the press shows at once, whatever the engine is
        // doing; `the hilite` itself is left alone.
        if (d.autoHilite) el.classList.add("xt-autohilite");
        if (d.hoverIcon) {
          el.classList.add("xt-has-hover");
          const img = doc.createElement("img");
          img.className = "xt-icon xt-icon-hover";
          img.src = d.hoverIcon;
          img.alt = "";
          img.draggable = false;
          el.querySelector(".xt-icon-main")?.after(img);
        }
        if (d.iconGravity) el.classList.add(`xt-icon-${d.iconGravity}`);
        if (d.armed) el.classList.add("xt-armed");
        if (d.autoArm) el.classList.add("xt-autoarm");
        if (d.armFill) el.classList.add("xt-arm-fill");
        if (!d.armBorder) el.classList.add("xt-arm-noborder");
        const clicked = async () => {
          // BTN-11: the engine turns the rest of the family off.
          if (d.family && d.autoHilite) await events.set(d.ref, "hilite", "true", true);
          events.send(d.ref, "mouseUp");
        };
        // EVT-22: from the release, as Safari may send no click.
        clickOnRelease(el, d.ref, clicked);
      }
      break;
    case "graphic":
      if (d.shape) buildShape(doc, el, d.shape);
      if (d.edgePicture) {
        // Over the shape, and over a box's own line, which is its border.
        const edge = doc.createElement("div");
        const line = -(parseFloat(d.style.border) || 0);
        edge.className = "xt-edge-picture";
        Object.assign(edge.style, {
          left: `${line}px`,
          top: `${line}px`,
          width: `${d.box.width}px`,
          height: `${d.box.height}px`,
          background: `${d.edgePicture.url} 0 0 / 100% 100% no-repeat`,
        });
        el.append(edge);
      }
      // A click sends mouseUp, as to the other parts (EVT-10): an SVG
      // Icon (a graphic) is often a button's picture.
      clickOnRelease(el, d.ref, () => events.send(d.ref, "mouseUp"));
      break;
    case "field":
      if (d.list) {
        listField(doc, el, d, events);
        el.inert = !d.enabled;
        el.addEventListener("scroll", () => fieldScrolled(el, d.ref, events));
        el.xtScroll = d.scroll;
        break;
      }
      if (d.runs) {
        styledField(doc, el, d.runs, d.lineCss, d.lineMark);
        // Clicking link text in a locked field sends linkClicked with the
        // link (STY-8), as LiveCode does: on the release, after a press on
        // the same link (remembered apart from the element, which a redraw
        // may replace in between, as for a locked field's mouseUp).
        el.addEventListener("pointerdown", (e) => {
          const span = e.target.closest?.("[data-link]");
          pressedLink = e.button === 0 && span && el.readOnly ? { ref: d.ref, link: span.dataset.link } : null;
        });
        el.addEventListener("pointerup", (e) => {
          const span = e.target.closest?.("[data-link]");
          const pressed = pressedLink;
          pressedLink = null;
          if (pressed && span && pressed.ref === d.ref && pressed.link === span.dataset.link) {
            visitedLinks.add(`${d.ref}\n${pressed.link}`);
            span.classList.add("xt-visited");
            events.send(d.ref, "linkClicked", [pressed.link]);
          }
        });
      } else el.value = d.text;
      el.readOnly = d.readOnly;
      el.disabled = !d.enabled;
      if (el.tagName === "TEXTAREA" && !d.readOnly) textUndo(el, d.ref, events);
      // Before the text goes to the engine: a script's quotes stay plain.
      if (d.scriptColors) plainQuotes(el);
      el.addEventListener("input", () => {
        typedInto(el, d.ref);
        events.set(d.ref, "text", el.value);
        // PAR-5: a line more or less looks as the engine now says it does.
        if (d.lineCss && el.value.split("\n").length !== el.querySelectorAll(".xt-line").length) events.redraw?.();
      });
      if (d.completes) completionKeys(el, d.ref, events);
      fieldMessages(el, d.ref, events);
      if (d.scriptColors) scriptLayer(doc, el, d, events);
      if (d.completes) completionOffers(el, d.ref, events);
      el.xtScroll = d.scroll;
      el.addEventListener("scroll", () => fieldScrolled(el, d.ref, events));
      // A locked field's mouseUp comes on the button's release, not on
      // "click": focusing it can redraw the card between press and
      // release, and a browser sends "click" only when both land on the
      // same element.
      // The press is remembered by reference, since the element may be
      // a new one by the release.
      if (d.readOnly) {
        el.addEventListener("pointerdown", (e) => {
          if (e.button === 0) pressedField = d.ref;
        });
        el.addEventListener("pointerup", (e) => {
          const pressed = pressedField === d.ref;
          pressedField = null;
          if (e.button === 0 && pressed) events.send(d.ref, "mouseUp");
        });
      }
      break;
    case "scrollbar":
      buildSlider(el, d, events);
      break;
    case "image":
      if (d.src) {
        showPicture(el, d.src, events, d.filePaths);
        el.alt = d.name;
      }
      if (d.pictFile && events.picturePng) showPictFile(el, d.pictFile, events, d.filePaths);
      // Drawn with everything else, not a moment later: the card doesn't
      // flicker when it is drawn again (TL-8).
      el.decoding = "sync";
      // Not the browser's own drag of a picture (EVT-11): it would cancel
      // the press, so `the mouse` went up while a script followed a drag.
      el.draggable = false;
      if (d.center) stretchCenter(el, d.center);
      if (d.turned) turnedImages.set(el, d.turned);
      if (d.draw && events.pixels) drawPixels(doc, d.ref, d.draw, events);
      clickOnRelease(el, d.ref, () => events.send(d.ref, "mouseUp"));
      seeThroughImages(doc, el);
      break;
    case "group":
      if (d.clear) el.classList.add("xt-group-clear");
      if (d.tabGroup) el.dataset.tabGroup = "true";
      for (const child of d.children) el.append(build(doc, child, events));
      if (d.scrolls) {
        el.classList.add("xt-scrolls");
        scrollbarExtras(el, d);
        el.xtFree = d.free;
        el.xtScroll = d.scroll;
        el.addEventListener("scroll", () => fieldScrolled(el, d.ref, events));
        if (d.clear) watchBars(doc);
      }
      el.addEventListener("click", (e) => {
        if (e.target === el && !onOwnBar(el, e)) events.send(d.ref, "mouseUp");
      });
      break;
    default:
      clickOnRelease(el, d.ref, () => events.send(d.ref, "mouseUp"));
  }
  // FOC-1: Tab passes it by; FOC-2: no ring while it has the focus.
  if (d.traversal === false) {
    el.dataset.noKeys = "";
    // FOC-3: nor does a click give a locked field the focus, its caret, and
    // its ring, as in the cells of a data grid's table; it still sends its
    // mouse messages. Text to be selected needs traversalOn.
    el.addEventListener("mousedown", (e) => {
      if (el.matches("textarea") && el.readOnly) e.preventDefault();
    });
    for (const f of [el, ...el.querySelectorAll("input, textarea, button, [tabindex]")]) f.tabIndex = -1;
  }
  if (!d.focusRing) el.classList.add("xt-no-focus-ring");
  if (d.kind === "button" && mnemonicOf(d)) el.dataset.mnemonic = mnemonicOf(d).toLowerCase();
  // BTN-12: found by its key (findAccelButton).
  if (d.accelKey) {
    el.dataset.accelKey = d.accelKey;
    el.dataset.accelMods = d.accelMods;
  }
  if (d.kind === "field") fieldExtras(doc, el, d);
  return el;
}

/**
 * An image's `centerRect` (IMG-18): only that part of its picture stretches
 * both ways, the sides one way, and the corners not at all. That is how CSS
 * draws a border picture, so it is drawn as one, and the plain picture is
 * moved out of sight. The sides are counted from the picture's own edges,
 * so this waits until its size is known.
 */
function stretchCenter(img, [left, top, right, bottom]) {
  const set = () => {
    const [w, h] = [img.naturalWidth, img.naturalHeight];
    // One that isn't inside the picture has nothing to stretch.
    if (!(left >= 0 && top >= 0 && right > left && bottom > top && right <= w && bottom <= h)) return;
    const sides = [top, w - right, h - bottom, left];
    Object.assign(img.style, {
      boxSizing: "border-box",
      border: "0 solid transparent",
      borderImageSource: `url("${img.src}")`,
      borderImageSlice: `${sides.join(" ")} fill`,
      borderImageWidth: sides.map((n) => `${n}px`).join(" "),
      borderImageRepeat: "stretch",
      objectFit: "none",
      objectPosition: "-99999px 0",
    });
  };
  if (img.complete && img.naturalWidth) set();
  else img.addEventListener("load", set, { once: true });
}

// ----- seeing through an image's clear pixels (IMG-4) ------------------------

/** Each picture's alpha at its drawn size: { key, width, height, alpha }. */
const alphas = new WeakMap();
/** How an image's picture is turned (IMG-19), for those that are. */
const turnedImages = new WeakMap();
/** For each page: where the mouse was last, and the check to run again. */
const seeingThrough = new WeakMap();

/** Is the picture fully transparent at this point of the page? A picture
 *  that can't be read (not loaded yet, or from elsewhere) is opaque. */
function clearAt(img, x, y) {
  if (!img.complete || !img.naturalWidth) return false;
  const r = img.getBoundingClientRect();
  const [w, h] = [Math.round(img.clientWidth), Math.round(img.clientHeight)];
  if (!w || !h) return false;
  const key = `${img.currentSrc || img.src} ${w} ${h}`;
  let cached = alphas.get(img);
  if (cached?.key !== key) {
    cached = { key, alpha: null };
    try {
      const canvas = img.ownerDocument.createElement("canvas");
      canvas.width = w;
      canvas.height = h;
      const c = canvas.getContext("2d", { willReadFrequently: true });
      c.drawImage(img, 0, 0, w, h);
      cached.alpha = c.getImageData(0, 0, w, h).data;
    } catch {
      // A picture from another place can't be read: it stays opaque.
    }
    alphas.set(img, cached);
  }
  if (!cached.alpha) return false;
  // The page's zoom: client pixels to the picture's.
  let px = Math.floor(((x - r.left) * w) / r.width);
  let py = Math.floor(((y - r.top) * h) / r.height);
  const turned = turnedImages.get(img);
  if (turned) {
    // From the middle, stretched and turned back (IMG-19).
    const { sin, cos, sx, sy, across } = turned;
    const zoom = r.width / across;
    const dx = (x - r.left - r.width / 2) / zoom / sx;
    const dy = (y - r.top - r.height / 2) / zoom / sy;
    px = Math.floor(dx * cos - dy * sin + w / 2);
    py = Math.floor(dx * sin + dy * cos + h / 2);
  }
  // Beside a turned picture is empty; beside another is not in the image.
  if (px < 0 || py < 0 || px >= w || py >= h) return Boolean(turned);
  return cached.alpha[(py * w + px) * 4 + 3] === 0;
}

/**
 * IMG-4: as in OpenXTalk (observed in OXT-Beyond 9.7.1, 2026-12-18), a
 * press on an image's fully transparent pixels goes to what is under it.
 * The browser hit-tests boxes, so as the mouse moves, an image under it
 * that is clear there stops taking the mouse, and takes it again where it
 * isn't. Only while browsing: editing and painting leave the parts inert
 * and use their rects, so new paint goes into a transparent image.
 */
function seeThroughImages(doc, img) {
  // A redraw makes new elements: each is checked where the mouse is now,
  // and again once its picture has loaded.
  const known = seeingThrough.get(doc);
  if (known) {
    queueMicrotask(known.again);
    img.addEventListener("load", known.again);
    return;
  }
  const last = { x: -1, y: -1, mouse: false };
  const passing = new Set();
  const check = (e) => {
    if (e.pointerType && e.pointerType !== "mouse") return;
    // While a button is down, the press already has its target.
    if (e.buttons) return;
    last.x = e.clientX;
    last.y = e.clientY;
    last.mouse = true;
    for (const img of passing) {
      if (!img.isConnected) passing.delete(img);
    }
    for (const img of doc.querySelectorAll("img.xt-image")) {
      const r = img.getBoundingClientRect();
      const over = e.clientX >= r.left && e.clientX < r.right && e.clientY >= r.top && e.clientY < r.bottom;
      const clear = over && !img.inert && clearAt(img, e.clientX, e.clientY);
      // A class, not the element's style, which a redraw in place sets.
      img.classList.toggle("xt-see-through", clear);
      if (clear) passing.add(img);
      else passing.delete(img);
    }
  };
  const again = () => last.mouse && check({ clientX: last.x, clientY: last.y, buttons: 0 });
  seeingThrough.set(doc, { again });
  doc.addEventListener("pointermove", check, { capture: true });
  doc.addEventListener("pointerover", check, { capture: true });
  queueMicrotask(again);
  img.addEventListener("load", again);
}

/** The slider's thumb is this wide at most, in pixels (SLD-1). */
const THUMB = 18;

/**
 * A slider drawn as today's systems draw theirs (SLD-1): a thin rounded
 * track, filled up to a round thumb. It is still the browser's own range
 * input, so keys and screen readers work as they do everywhere.
 */
function buildSlider(el, d, events) {
  // SCB-1: the thumb is round on a scale, long on a scrollbar (a fifth of
  // its length, at least 24 pixels), and a progress bar has none. SCB-3: a
  // scrollbar's thumbSize says how much of the range its thumb covers; the
  // thumb goes only as far as leaves room for that.
  const range = Math.abs(d.max - d.min);
  const sized = d.scrollStyle === "scrollbar" && d.thumbSize !== undefined && range > 0;
  const share = sized ? Math.min(1, d.thumbSize / range) : 1 / 5;
  const across = d.vertical ? d.box.width : d.box.height;
  const along = d.vertical ? d.box.height : d.box.width;
  const thumb =
    d.scrollStyle === "progress" ? 0 : d.scrollStyle === "scrollbar" ? Math.min(along, Math.max(24, Math.round(along * share))) : Math.min(THUMB, across);
  el.type = "range";
  el.classList.add("xt-slider", `xt-sb-${d.scrollStyle}`);
  if (d.unfilled) el.classList.add("xt-unfilled");
  el.style.setProperty("--xt-across", `${across}px`);
  el.min = String(d.min);
  el.max = String(sized ? d.max - d.thumbSize : d.max);
  // SCB-6: a browser's slider can't have its least value above its most, so
  // one that runs backwards is the same slider turned around.
  if (d.reversed) {
    el.dataset.reversed = "";
    el.style.direction = "rtl";
  }
  // Fractions, when a script set some, as in a range from 0 to 1.
  el.step = "any";
  el.value = String(d.value);
  el.disabled = !d.enabled;
  if (d.vertical) {
    el.classList.add("xt-vertical");
    el.style.writingMode = "vertical-lr";
  }
  el.style.setProperty("--xt-thumb", `${thumb}px`);
  if (d.accent) el.style.setProperty("--xt-accent", d.accent);
  if (d.ring) el.style.setProperty("--xt-ring", d.ring);
  if (d.showValue) showsValue(el, d);
  fillSlider(el);
  // A progress bar shows a value; only a script moves it (SCB-1).
  if (d.scrollStyle === "progress") {
    el.tabIndex = -1;
    el.addEventListener("pointerdown", (e) => e.preventDefault());
    el.addEventListener("keydown", (e) => e.preventDefault());
    el.addEventListener("pointerup", (e) => {
      if (e.button === 0) events.send(d.ref, "mouseUp");
    });
    return;
  }
  el.addEventListener("input", () => sliderMoved(el, d.ref, events));
  // SCB-3: the arrow keys go by the lineIncrement and Page Up and Page Down
  // by the pageIncrement, each with its message.
  el.addEventListener("keydown", (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    // Up is back on a scrollbar, and more on a slider, as sliders have it.
    const back = d.scrollStyle === "scrollbar" || d.vertical ? -1 : 1;
    const [step, message] =
      {
        ArrowLeft: [-d.line, "scrollbarLineDec"],
        ArrowRight: [d.line, "scrollbarLineInc"],
        ArrowUp: back < 0 ? [-d.line, "scrollbarLineDec"] : [d.line, "scrollbarLineInc"],
        ArrowDown: back < 0 ? [d.line, "scrollbarLineInc"] : [-d.line, "scrollbarLineDec"],
        PageUp: back < 0 ? [-d.page, "scrollbarPageDec"] : [d.page, "scrollbarPageInc"],
        PageDown: back < 0 ? [d.page, "scrollbarPageInc"] : [-d.page, "scrollbarPageDec"],
        Home: [-Infinity, "scrollbarBeginning"],
        End: [Infinity, "scrollbarEnd"],
      }[e.key] ?? [];
    if (!message) return;
    e.preventDefault();
    stepSlider(el, d, step, message, events);
  });
  // The browser's own drag ends when a script that shows the value redraws
  // the card, and its thumb with it. So the page follows the pointer, and
  // finds the slider shown now by its reference.
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || el.disabled) return;
    el.focus();
    dragSlider(el, d, thumb, e, events);
  });
}

/** How far along its slider's value is from its start, from 0 to 1. */
function sliderPart(el) {
  const [min, max, value] = [el.min, el.max, el.value].map(Number);
  if (max <= min) return 0;
  const part = (value - min) / (max - min);
  return el.dataset.reversed === undefined ? part : 1 - part;
}

/** Fill the track up to the thumb. */
function fillSlider(el) {
  el.style.setProperty("--xt-at", String(sliderPart(el)));
  el.xtShowValue?.();
}

/**
 * SCB-5: a scale's value, under the thumb, or to its right on a vertical
 * one, as OpenXTalk's dictionary has it. A range input can't hold text, so
 * the text is a small picture behind the track, which moves aside for it.
 */
function showsValue(el, d) {
  const size = 11;
  if (d.vertical) el.style.paddingRight = `${Math.max(0, d.box.width - THUMB)}px`;
  else el.style.paddingBottom = `${size + 2}px`;
  el.style.boxSizing = "border-box";
  el.xtShowValue = () => {
    const text = escapeXml(shownNumber(Number(el.value), d.numberFormat));
    const at = sliderPart(el);
    const { width, height } = d.box;
    const color = escapeXml(el.isConnected ? getComputedStyle(el).color : "gray");
    // Kept inside the box at both ends.
    const half = (text.length * size * 0.6) / 2;
    const x = d.vertical ? THUMB + 2 : Math.min(width - half, Math.max(half, THUMB / 2 + at * (width - THUMB)));
    const y = d.vertical ? Math.min(height - 2, THUMB / 2 + at * (height - THUMB) + size / 3) : height - 2;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><text x="${x}" y="${y}" font-family="system-ui, sans-serif" font-size="${size}" fill="${color}" text-anchor="${d.vertical ? "start" : "middle"}">${text}</text></svg>`;
    el.style.background = `url("data:image/svg+xml,${encodeURIComponent(svg)}") no-repeat 0 0 border-box`;
    el.dataset.shows = shownNumber(Number(el.value), d.numberFormat);
  };
  // Its color is known once it is on the card.
  queueMicrotask(() => el.isConnected && el.xtShowValue());
}

/** Text as it goes in a picture's XML. */
function escapeXml(text) {
  return String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
}

/** A number by a numberFormat such as `0.00` or `#.##` (FMT). */
function shownNumber(n, format) {
  const [whole, part = ""] = (format || "0.######").split(".");
  const least = part.replace(/[^0]/g, "").length;
  return n.toLocaleString("en-US", {
    useGrouping: false,
    minimumIntegerDigits: Math.max(1, whole.replace(/[^0]/g, "").length),
    minimumFractionDigits: least,
    maximumFractionDigits: Math.max(least, part.length),
  });
}

/**
 * Move a slider by a step (SCB-3), and tell its script with the step's own
 * message, or `scrollbarDrag` when nothing handles that one, as OpenXTalk's
 * dictionary describes.
 */
function stepSlider(el, d, step, message, events) {
  const [min, max, value] = [el.min, el.max, el.value].map(Number);
  const next = String(Math.min(max, Math.max(min, sliderValue(d, value + (d.reversed ? -step : step), min, max))));
  if (next === el.value) return;
  el.value = next;
  sliderMoved(el, d.ref, events, events.heard?.(d.ref, message) ? message : "scrollbarDrag");
}

/** Whole numbers, except across a short range, which has fractions. */
function sliderValue(d, value, min, max) {
  const range = Math.abs(d.max - d.min);
  if (range >= 10 || value <= min || value >= max) return Number.isInteger(value) || range < 10 ? value : Math.round(value);
  return Number(value.toPrecision(4));
}

/** Follow the pointer from a press on a slider to its release (SLD-2). */
function dragSlider(el, d, thumb, start, events) {
  const doc = el.ownerDocument;
  const shown = () => (el.isConnected ? el : doc.querySelector(`[data-ref="${CSS.escape(d.ref)}"]`));
  // How far along the track the pointer is, in pixels, and how far the
  // thumb can go: measured as drawn, as a card may be scaled (WIN-32).
  const along = (now, e) => {
    const r = now.getBoundingClientRect();
    const size = thumb * zoomOf(now);
    return d.vertical ? [e.clientY - r.top - size / 2, r.height - size] : [e.clientX - r.left - size / 2, r.width - size];
  };
  // A press on the thumb keeps hold of it where it is; one on the track
  // brings the thumb there.
  const [at, room] = along(el, start);
  const off = at - sliderPart(el) * room;
  const onThumb = Math.abs(off) <= (thumb * zoomOf(el)) / 2;
  // SCB-3: beside a scrollbar's thumb, a press goes a page that way, and
  // goes on while it is held, until the thumb is under the pointer.
  if (d.scrollStyle === "scrollbar" && !onThumb) return pageSlider(el, d, thumb, start, off > 0, { shown, along, events });
  const held = onThumb ? off : 0;
  const follow = (e) => {
    const now = shown();
    if (!now) return;
    const [place, length] = along(now, e);
    const way = length > 0 ? Math.min(1, Math.max(0, (place - held) / length)) : 0;
    const part = d.reversed ? 1 - way : way;
    const [min, max] = [Number(now.min), Number(now.max)];
    const value = String(sliderValue(d, min + part * (max - min), min, max));
    if (value === now.value) return;
    now.value = value;
    sliderMoved(now, d.ref, events);
  };
  // The browser's mousedown comes after pointerdown, perhaps once the card
  // is redrawn: wherever it lands, it starts no drag and takes no focus.
  const still = (e) => e.preventDefault();
  doc.addEventListener("mousedown", still, true);
  const done = () => {
    doc.removeEventListener("mousedown", still, true);
    doc.removeEventListener("pointermove", follow);
    doc.removeEventListener("pointerup", done);
    doc.removeEventListener("pointercancel", done);
  };
  doc.addEventListener("pointermove", follow);
  doc.addEventListener("pointerup", done);
  doc.addEventListener("pointercancel", done);
  follow(start);
}

/** A press beside a scrollbar's thumb: a page at a time (SCB-3). */
function pageSlider(el, d, thumb, start, forward, { shown, along, events }) {
  const doc = el.ownerDocument;
  let pointer = start;
  const step = () => {
    const now = shown();
    if (!now) return;
    const [at, room] = along(now, pointer);
    const off = at - sliderPart(now) * room;
    // The thumb is there, or the pointer went to its other side.
    if (forward ? off <= (thumb * zoomOf(now)) / 2 : off >= -(thumb * zoomOf(now)) / 2) return;
    stepSlider(now, d, forward ? d.page : -d.page, forward ? "scrollbarPageInc" : "scrollbarPageDec", events);
  };
  const still = (e) => e.preventDefault();
  const moved = (e) => (pointer = e);
  // As a held key repeats: a pause first, then steadily.
  let timer = setTimeout(function again() {
    step();
    timer = setTimeout(again, 80);
  }, 400);
  const done = () => {
    clearTimeout(timer);
    doc.removeEventListener("mousedown", still, true);
    doc.removeEventListener("pointermove", moved);
    doc.removeEventListener("pointerup", done);
    doc.removeEventListener("pointercancel", done);
  };
  doc.addEventListener("mousedown", still, true);
  doc.addEventListener("pointermove", moved);
  doc.addEventListener("pointerup", done);
  doc.addEventListener("pointercancel", done);
  step();
}

/** Sliders whose `scrollbarDrag` is running, with the value to send next. */
const sliding = new Map();

/**
 * The person moved a slider: its thumbPosition follows at once, and its
 * script gets `scrollbarDrag` with the value (SLD-2), or the message of the
 * step it took (SCB-3). While a handler runs
 * only the newest value waits, so a fast drag never piles up messages.
 */
function sliderMoved(el, ref, events, message = "scrollbarDrag") {
  fillSlider(el);
  if (sliding.has(ref)) {
    sliding.set(ref, [el.value, message]);
    return;
  }
  const tell = (value, message) => {
    sliding.set(ref, null);
    events.set(ref, "thumbPosition", value);
    Promise.resolve(events.send(ref, message, [value])).finally(() => {
      const next = sliding.get(ref);
      sliding.delete(ref);
      if (next && next[0] !== value) tell(...next);
    });
  };
  tell(el.value, message);
}

/**
 * The colors of a script (IDE-8). The field stays a plain textarea, so
 * typing, undo, and the caret are the browser's own; its text is made
 * see-through, and a layer over it, which takes no clicks, draws the same
 * text in colors, in the same font at the same place, and scrolls with it.
 * If the engine can't say what the words are, the plain text shows.
 */
/**
 * A script field's quotes stay plain (IDE-17, maintainer 2026-12-17): the
 * system's smart quotes, spelling, and autocorrect are off, and a curly
 * quote typed or pasted becomes `"` or `'` as it arrives. Only fields that
 * color scripts; others keep the system's ways.
 */
function plainQuotes(el) {
  el.spellcheck = false;
  el.setAttribute("autocorrect", "off");
  el.setAttribute("autocapitalize", "off");
  el.addEventListener("input", () => {
    const was = el.value;
    const plain = was.replace(/[\u201C\u201D\u201E\u201F\u2033]/g, '"').replace(/[\u2018\u2019\u201A\u201B\u2032]/g, "'");
    if (plain === was) return;
    // One character for one: the selection stays where it was.
    const [from, to] = [el.selectionStart, el.selectionEnd];
    el.value = plain;
    el.setSelectionRange(from, to);
  });
}

function scriptLayer(doc, el, d, events) {
  const layer = doc.createElement("div");
  layer.className = "xt-script-layer";
  layer.setAttribute("aria-hidden", "true");
  const text = doc.createElement("div");
  layer.append(text);
  // One element a line, so a change redraws only the lines it touched.
  let lines = [];
  const drawn = (line) => {
    const row = doc.createElement("div");
    let at = 0;
    for (const { start, length, kind } of line.words) {
      row.append(line.text.slice(at, start));
      const span = doc.createElement("span");
      span.className = `xt-word-${kind}`;
      if (d.scriptColors[kind]) span.style.color = d.scriptColors[kind];
      span.textContent = line.text.slice(start, start + length);
      row.append(span);
      at = start + length;
    }
    // An empty line is as high as any other.
    row.append(line.text.slice(at) || (at ? "" : "\u200b"));
    return row;
  };
  const place = () => {
    // The part of the field inside its border and scrollbars.
    layer.style.left = `${d.box.left + el.clientLeft}px`;
    layer.style.top = `${d.box.top + el.clientTop}px`;
    layer.style.width = `${el.clientWidth}px`;
    layer.style.height = `${el.clientHeight}px`;
    text.style.transform = `translate(${-el.scrollLeft}px, ${-el.scrollTop}px)`;
  };
  const draw = () => {
    const words = events.scriptWords?.(el.value);
    el.classList.toggle("xt-script", Boolean(words));
    layer.hidden = !words || el.hidden;
    if (!words) return;
    let w = 0;
    let start = 0;
    const now = el.value.split("\n").map((line) => {
      const end = start + line.length;
      const own = [];
      for (; w < words.length && words[w].start < end; w++) own.push({ ...words[w], start: words[w].start - start });
      start = end + 1;
      return { text: line, words: own, key: `${line}\n${own.map((o) => `${o.start} ${o.kind}`)}` };
    });
    let top = 0;
    while (top < now.length && top < lines.length && now[top].key === lines[top].key) top++;
    let same = 0;
    while (same < now.length - top && same < lines.length - top && now.at(-1 - same).key === lines.at(-1 - same).key) same++;
    for (let i = lines.length - same - 1; i >= top; i--) text.children[i].remove();
    const next = text.children[top] ?? null;
    for (const line of now.slice(top, now.length - same)) text.insertBefore(drawn(line), next);
    lines = now;
    place();
  };
  el.addEventListener("input", draw);
  el.addEventListener("scroll", place);
  // Once the card is in the page, which is when the field has its size and
  // its styles, and before anything is painted.
  queueMicrotask(() => {
    if (!el.isConnected) return;
    for (const old of el.parentNode.querySelectorAll(":scope > .xt-script-layer")) if (old.dataset.for === d.ref) old.remove();
    layer.dataset.for = d.ref;
    const css = doc.defaultView.getComputedStyle(el);
    // A "normal" line height is the browser's to choose, and WebKit (the
    // Mac app's) may choose differently for a textarea and for the layer's
    // text, so the lines drift apart: both get the same height in pixels.
    if (css.lineHeight === "normal") el.style.lineHeight = `${Math.round(parseFloat(css.fontSize) * 1.25)}px`;
    for (const name of SCRIPT_LAYER_STYLES) text.style[name] = css[name];
    layer.style.color = css.color;
    el.after(layer);
    draw();
  });
}

/** What the layer's text takes from its field, to lie exactly over it. */
const SCRIPT_LAYER_STYLES = [
  "fontFamily", "fontSize", "fontWeight", "fontStyle", "fontStretch", "fontKerning", "fontFeatureSettings",
  "fontVariantLigatures", "lineHeight", "letterSpacing", "wordSpacing", "textAlign", "textIndent", "tabSize", "whiteSpace",
  "overflowWrap", "wordBreak", "direction", "paddingTop", "paddingRight", "paddingBottom", "paddingLeft",
];

// ----- completing words and snippets (IDE-9) ----------------------------------
// Kept here, not on the element, since a redraw replaces the element.

/** The choices shown: { ref, list, from, choices, at, moved }, or null. */
let completing = null;
/** The snippet being filled in: { ref, stops: [{ number, start, end }], now,
 *  value }, or null. `now` is the stop the caret is in. */
let filling = null;
/** The script field last used, for a snippet chosen from a menu. */
let lastScript = null;
/** True while text goes in from here, so it isn't taken for typing. */
let inserting = false;

function closeChoices() {
  completing?.list.remove();
  completing = null;
}

/** Keys for the choices and a snippet's stops, before the field's own. */
function completionKeys(el, ref, events) {
  el.addEventListener("keydown", (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    const take = () => {
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    if (completing?.ref === ref) {
      const way = { ArrowDown: 1, ArrowUp: -1 }[e.key];
      if (way && !e.shiftKey) {
        take();
        const n = completing.choices.length;
        completing.at = (completing.at + way + n) % n;
        completing.moved = true;
        return showChosen();
      }
      // Return types a new line, as ever, unless a choice was picked out
      // with the arrow keys.
      if ((e.key === "Tab" && !e.shiftKey) || (e.key === "Enter" && completing.moved)) {
        take();
        const { from, choices, at } = completing;
        return acceptChoice(el, ref, events, from, choices[at]);
      }
      if (e.key === "Escape") {
        take();
        return closeChoices();
      }
      if (["ArrowLeft", "ArrowRight", "Home", "End", "PageUp", "PageDown", "ArrowUp", "ArrowDown"].includes(e.key)) closeChoices();
    }
    if (filling?.ref === ref) {
      const start = filling.stops[filling.now].start;
      const end = filling.stops[filling.now].end;
      const here = el.value === filling.value && el.selectionStart >= start && el.selectionEnd <= end;
      if (!here) filling = null;
      else if (e.key === "Tab") {
        take();
        nextStop(el, ref, events, e.shiftKey ? -1 : 1);
      } else if (e.key === "Escape") {
        take();
        filling = null;
      }
    }
  });
}

/** Offer choices as a word is typed, once its colors are drawn. */
function completionOffers(el, ref, events) {
  const remember = () => (lastScript = { ref, events, doc: el.ownerDocument, start: el.selectionStart, end: el.selectionEnd });
  el.addEventListener("input", (e) => {
    if (inserting) return;
    followStops(el, ref);
    // Not while a snippet's stop is filled in: Tab goes to the next one.
    if (filling?.ref === ref) return closeChoices();
    const typed = e.inputType === "insertText" || e.inputType === "insertCompositionText";
    if (typed || (completing && e.inputType === "deleteContentBackward")) offerChoices(el, ref, events);
    else closeChoices();
  });
  for (const name of ["focus", "blur", "keyup", "mouseup", "select"]) {
    el.addEventListener(name, () => {
      if (!restoring) remember();
    });
  }
  el.addEventListener("blur", () => {
    if (!restoring) closeChoices();
  });
  el.addEventListener("pointerdown", closeChoices);
  el.addEventListener("scroll", closeChoices);
}

function offerChoices(el, ref, events) {
  closeChoices();
  const caret = el.selectionStart;
  if (caret !== el.selectionEnd) return;
  const offer = events.complete?.(ref, el.value, caret);
  if (!offer?.choices.length) return;
  const place = placeOf(el, offer.from);
  if (!place) return;
  const doc = el.ownerDocument;
  const list = doc.createElement("div");
  const dark = el.closest(".xt-window")?.classList.contains("xt-dark");
  list.className = `xt-choices ${dark ? "xt-dark" : "xt-light"}`;
  list.setAttribute("role", "listbox");
  for (const [i, choice] of offer.choices.entries()) {
    const row = doc.createElement("div");
    row.className = "xt-choice";
    row.setAttribute("role", "option");
    const part = (cls, text) => {
      const span = doc.createElement("span");
      span.className = cls;
      span.textContent = text;
      row.append(span);
    };
    part("xt-choice-label", choice.label);
    part("xt-choice-note", choice.note);
    part("xt-choice-kind", choice.kind);
    // On the press, and the field keeps the focus.
    row.addEventListener("pointerdown", (e) => {
      e.preventDefault();
      acceptChoice(el, ref, events, offer.from, offer.choices[i]);
    });
    list.append(row);
  }
  doc.body.append(list);
  completing = { ref, list, from: offer.from, choices: offer.choices, at: 0, moved: false };
  showChosen();
  // Below the word, or above it where there is no room.
  const view = doc.defaultView;
  const height = list.offsetHeight;
  const below = place.bottom + 2 + height <= view.innerHeight;
  list.style.top = `${below ? place.bottom + 2 : Math.max(0, place.top - 2 - height)}px`;
  list.style.left = `${Math.max(0, Math.min(place.left, view.innerWidth - list.offsetWidth))}px`;
}

function showChosen() {
  for (const [i, row] of [...completing.list.children].entries()) {
    row.setAttribute("aria-selected", String(i === completing.at));
    if (i === completing.at) row.scrollIntoView?.({ block: "nearest" });
  }
}

/** Where a character of a script is in the window, from its colored layer. */
function placeOf(el, at) {
  const layer = el.nextElementSibling;
  if (!layer?.classList.contains("xt-script-layer") || layer.hidden) return null;
  const before = el.value.slice(0, at).split("\n");
  const row = layer.firstChild.children[before.length - 1];
  if (!row) return null;
  let left = before.at(-1).length;
  const doc = el.ownerDocument;
  const walk = doc.createTreeWalker(row, 4); // text only
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    if (left < node.length) {
      const range = doc.createRange();
      range.setStart(node, left);
      range.setEnd(node, left + 1);
      return range.getBoundingClientRect();
    }
    left -= node.length;
  }
  return null;
}

// ----- undo in text fields (KEY-12) --------------------------------------------
// A browser forgets what could be undone in a field once the field is drawn
// again, or even moved, and a click on a button draws the window again. So
// the page keeps each field's changes itself, by the field's reference.

/** The fields' changes: ref to { now, past, next, from, kind }. `now` is the
 *  text after the last one, so a text a script has set is noticed. */
const textHistories = new Map();
/** The most changes kept for a field. */
const MOST_UNDOS = 500;
/** True while undo or redo puts text in, which is no new change. */
let undoing = false;

/** Before a change: where the selection is, and the text if it isn't known. */
function noteText(el, ref) {
  let h = textHistories.get(ref);
  if (!h || h.now !== el.value) {
    h = { now: el.value, past: [], next: [], kind: "" };
    textHistories.set(ref, h);
  }
  h.from = [el.selectionStart, el.selectionEnd];
}

/** After a change: what went out, and what came in, where. */
function recordText(el, ref, inputType = "") {
  const h = textHistories.get(ref);
  const [old, text] = [h?.now, el.value];
  if (!h || undoing || old === text) return;
  // Up to the caret, so a letter typed beside its like is found in place.
  const most = Math.min(old.length, text.length, h.from[0]);
  let at = 0;
  while (at < most && old[at] === text[at]) at += 1;
  let end = 0;
  while (end < Math.min(old.length, text.length) - at && old.at(-1 - end) === text.at(-1 - end)) end += 1;
  const step = {
    at,
    out: old.slice(at, old.length - end),
    in: text.slice(at, text.length - end),
    before: h.from,
    after: [el.selectionStart, el.selectionEnd],
  };
  h.now = text;
  h.next = [];
  // A word typed, or a run of letters deleted, is one change.
  const last = h.past.at(-1);
  const typed = inputType === "insertText" && !step.out && step.in.length === 1 && step.in !== "\n";
  const erased = inputType === "deleteContentBackward" && !step.in && step.out.length === 1;
  const kind = typed ? "typed" : erased ? "erased" : "";
  if (kind && kind === h.kind) {
    const newWord = /\s$/.test(last.in) && !/\s/.test(step.in);
    if (typed && last.at + last.in.length === at && !newWord) {
      last.in += step.in;
      last.after = step.after;
      return;
    }
    if (erased && at + 1 === last.at) {
      Object.assign(last, { at, out: step.out + last.out, after: step.after });
      return;
    }
  }
  h.kind = kind;
  h.past.push(step);
  if (h.past.length > MOST_UNDOS) h.past.shift();
}

/** Take back the last change in a field, or make it again. False for none. */
function undoInField(el, ref, events, redo) {
  const h = textHistories.get(ref);
  if (!h || h.now !== el.value) return false;
  const step = (redo ? h.next : h.past).pop();
  if (!step) return false;
  (redo ? h.past : h.next).push(step);
  h.kind = "";
  const [gone, back] = redo ? [step.out, step.in] : [step.in, step.out];
  closeChoices();
  filling = null;
  undoing = inserting = true;
  try {
    el.setRangeText(back, step.at, step.at + gone.length, "end");
    h.now = el.value;
    el.dispatchEvent(new (el.ownerDocument.defaultView.Event)("input", { bubbles: true }));
  } finally {
    undoing = inserting = false;
  }
  choose(el, ref, events, ...(redo ? step.after : step.before));
  showCaretLine(el);
  return true;
}

/** Keep a field's changes, and undo them with the usual keys. */
function textUndo(el, ref, events) {
  el.addEventListener("beforeinput", (e) => {
    // The browser's own Undo, as from its menus.
    if (e.inputType === "historyUndo" || e.inputType === "historyRedo") {
      e.preventDefault();
      undoInField(el, ref, events, e.inputType === "historyRedo");
    } else if (!e.isComposing) noteText(el, ref);
  });
  // What an input method composes is one change, once it is done.
  el.addEventListener("compositionstart", () => noteText(el, ref));
  el.addEventListener("compositionend", () => recordText(el, ref));
  el.addEventListener("input", (e) => {
    if (!e.isComposing) recordText(el, ref, e.inputType);
  });
  el.addEventListener("keydown", (e) => {
    if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
    const key = e.key.toLowerCase();
    const redo = (key === "z" && e.shiftKey) || (key === "y" && e.ctrlKey);
    if (key !== "z" && !redo) return;
    e.preventDefault();
    if (undoInField(el, ref, events, redo)) e.stopPropagation();
  });
}

/** Undo or redo in a field, for a menu item. Call it when no script runs. */
export function undoText(docs, ref, events, redo) {
  const el = docs.flatMap((d) => [...d.querySelectorAll("textarea")]).find((f) => f.dataset.ref === ref);
  if (!el || el.readOnly || el.disabled) return false;
  el.focus();
  return undoInField(el, ref, events, redo);
}

/** Put text in place of a range, so undo takes it back. */
function replaceRange(el, ref, events, start, end, text) {
  noteText(el, ref);
  inserting = true;
  try {
    el.setSelectionRange(start, end);
    if (text === "") {
      if (start !== end) el.ownerDocument.execCommand?.("delete");
    } else if (!insertAsTyped(el, text)) {
      el.setRangeText(text, start, end, "end");
      el.dispatchEvent(new (el.ownerDocument.defaultView.Event)("input", { bubbles: true }));
    }
  } finally {
    inserting = false;
  }
}

/** Tell the engine where the caret is (SEL-2): no event says so here. */
function choose(el, ref, events, start, end) {
  el.setSelectionRange(start, end);
  events.selection?.(ref, toChars(el.value, start), toChars(el.value, end), shownSelection);
}

function acceptChoice(el, ref, events, from, choice) {
  closeChoices();
  replaceRange(el, ref, events, from, Math.max(from, el.selectionEnd), choice.insert);
  // Inside another snippet, the new one's stops take over.
  filling = null;
  if (!choice.stops.length) return;
  const stops = choice.stops.map((s) => ({ number: s.number, start: from + s.start, end: from + s.start + s.length }));
  filling = { ref, stops, now: 0, value: el.value };
  if (stops[0].number === 0) filling = null;
  choose(el, ref, events, stops[0].start, stops[0].end);
}

/** Keep a snippet's stops in place as its current one is typed in. */
function followStops(el, ref) {
  if (filling?.ref !== ref) return;
  const old = filling.value;
  const now = el.value;
  const here = filling.stops[filling.now];
  // What changed: it ends at the caret, and all after it is as it was.
  const oldEnd = old.length - (now.length - el.selectionStart);
  let start = 0;
  const most = Math.min(el.selectionStart, oldEnd);
  while (start < most && old[start] === now[start]) start++;
  if (oldEnd < start || start < here.start || oldEnd > here.end || old.slice(oldEnd) !== now.slice(el.selectionStart)) {
    filling = null; // Typed somewhere else: the snippet is done.
    return;
  }
  moveStops(here, now.length - old.length);
  filling.value = now;
}

/** A stop's text grew or shrank by `by`: it and all after it move. */
function moveStops(changed, by) {
  for (const s of filling.stops) if (s !== changed && s.start >= changed.end) [s.start, s.end] = [s.start + by, s.end + by];
  changed.end += by;
}

/** Leave a stop: its text goes to the others with its number, and the caret
 *  to the next number (`way` -1: the one before). 0, the last, ends it. */
function nextStop(el, ref, events, way) {
  const here = filling.stops[filling.now];
  const text = el.value.slice(here.start, here.end);
  for (const s of filling.stops.filter((s) => s !== here && s.number === here.number)) {
    if (el.value.slice(s.start, s.end) === text) continue;
    const by = text.length - (s.end - s.start);
    replaceRange(el, ref, events, s.start, s.end, text);
    moveStops(s, by);
  }
  filling.value = el.value;
  const numbers = [...new Set(filling.stops.map((s) => s.number))];
  const next = numbers[Math.max(0, numbers.indexOf(here.number) + way)];
  filling.now = filling.stops.findIndex((s) => s.number === next);
  const stop = filling.stops[filling.now];
  if (next === 0) filling = null;
  choose(el, ref, events, stop.start, stop.end);
}

/**
 * Put a snippet, by its name, where the caret last was in a script: for a
 * menu of them. Call it when no script is running. False if there is no
 * such field or snippet.
 */
export function insertSnippet(name) {
  if (!lastScript) return false;
  const { ref, events, doc, start, end } = lastScript;
  const el = doc.querySelector(`[data-ref="${CSS.escape(ref)}"]`);
  if (!el || el.readOnly || el.disabled) return false;
  const offer = events.complete?.(ref, el.value, start, name);
  if (!offer?.choices.length) return false;
  el.focus();
  el.setSelectionRange(start, end);
  acceptChoice(el, ref, events, start, offer.choices[0]);
  return true;
}

/**
 * Change a field's text as typing would, so undo takes it back (IDE-13):
 * only the part that differs is put in. Then select what comes after the
 * text `before`. Call it when no script is running.
 */
export function changeText(docs, ref, events, text, before, selected) {
  const el = docs.flatMap((d) => [...d.querySelectorAll("textarea")]).find((f) => f.dataset.ref === ref);
  if (!el || el.readOnly || el.disabled) return false;
  const old = el.value;
  let start = 0;
  while (start < old.length && start < text.length && old[start] === text[start]) start += 1;
  let end = 0;
  while (end < old.length - start && end < text.length - start && old.at(-1 - end) === text.at(-1 - end)) end += 1;
  el.focus();
  if (old !== text) replaceRange(el, ref, events, start, old.length - end, text.slice(start, text.length - end));
  choose(el, ref, events, before.length, before.length + selected.length);
  showCaretLine(el);
  return true;
}

/**
 * FLP-3: is there room in a field, as it is scrolled now, for another line
 * below the one the caret is on? Lines may wrap, so the text before the
 * caret is laid out in a copy as wide as the field's.
 */
function roomForLine(el) {
  const doc = el.ownerDocument;
  const text = String(el.value ?? el.textContent ?? "");
  const css = doc.defaultView.getComputedStyle(el);
  const copy = doc.createElement("div");
  for (const name of SCRIPT_LAYER_STYLES) copy.style[name] = css[name];
  Object.assign(copy.style, { position: "absolute", visibility: "hidden", boxSizing: "border-box", width: `${el.clientWidth}px`, height: "auto" });
  // A character at the end gives an empty last line its height.
  copy.textContent = `${text.slice(0, el.selectionEnd ?? text.length)}\u200b`;
  el.parentNode.append(copy);
  const bottom = copy.offsetHeight - parseFloat(css.paddingBottom || 0);
  const line = parseFloat(css.lineHeight) || parseFloat(css.fontSize) * 1.25;
  copy.remove();
  // Half a pixel, as sizes are rounded.
  return bottom + line <= el.scrollTop + el.clientHeight + 0.5;
}

/** The scrollbars of a field or a group: none, or as wide as it says. */
function scrollbarExtras(el, d) {
  // Safari before 18.2 doesn't know the style `scrollbar-width`.
  if (d.noBars) el.classList.add("xt-no-bars");
  else if (d.scrollbarWidth > 0) {
    el.classList.add("xt-sbw");
    el.style.setProperty("--xt-sbw", `${d.scrollbarWidth}px`);
  }
}

/** Is the pointer over the scrollbar at the element's right or bottom? */
function onOwnBar(el, e) {
  const r = el.getBoundingClientRect();
  if (e.clientX < r.left || e.clientX >= r.right || e.clientY < r.top || e.clientY >= r.bottom) return false;
  // Measured as drawn: the card may be scaled (WIN-32).
  const zoom = zoomOf(el);
  const [x, y] = [(e.clientX - r.left) / zoom - el.clientLeft, (e.clientY - r.top) / zoom - el.clientTop];
  return (x >= el.clientWidth && el.offsetWidth > el.clientWidth + 2 * el.clientLeft) || (y >= el.clientHeight && el.offsetHeight > el.clientHeight + 2 * el.clientTop);
}

/** Where the pointer was last, in each document with see-through groups that
 *  have scrollbars. */
const barsWatched = new WeakMap();

/**
 * SCL-6: a see-through group lets clicks through where it is empty (GRP-3),
 * but not at its scrollbar, and the style that lets them through is for the
 * whole element. So it has that style only while the pointer is elsewhere
 * in the group: a press with no move before it, as in a window behind, must
 * find the bar.
 */
function watchBars(doc) {
  let at = barsWatched.get(doc);
  const place = () => {
    for (const el of doc.querySelectorAll(".xt-group-clear.xt-scrolls")) el.classList.toggle("xt-off-bar", at.seen !== null && !onOwnBar(el, at.seen));
  };
  if (!at) {
    at = { seen: null };
    barsWatched.set(doc, at);
    const look = (e) => {
      // A drag of the bar may leave it, and goes on.
      if (e.buttons) return;
      at.seen = { clientX: e.clientX, clientY: e.clientY };
      place();
    };
    doc.addEventListener("pointermove", look, true);
    doc.addEventListener("pointerover", look, true);
  }
  // The group just drawn, once it is on the card.
  if (at.seen) queueMicrotask(place);
}

/** A field's lines, text direction, scrollbars, and autoTab (FLP-1 to FLP-4). */
function fieldExtras(doc, el, d) {
  if (d.showLines) {
    el.classList.add("xt-showlines");
    el.style.setProperty("--xt-line-h", `${d.lineHeight}px`);
  }
  if (d.textDirection !== "auto" || el.tagName === "TEXTAREA") el.dir = d.textDirection;
  scrollbarExtras(el, d);
  if (d.autoTab && !d.readOnly) {
    el.addEventListener("keydown", (e) => {
      if (e.key !== "Enter" || e.shiftKey || e.altKey || e.ctrlKey || e.metaKey) return;
      if (roomForLine(el)) return;
      // On the last visible line: on to the next field Tab would reach.
      const card = el.closest(".xt-card") ?? doc;
      const fields = [...card.querySelectorAll(".xt-field")].filter((f) => f.tabIndex >= 0 && !f.hidden);
      const next = fields[(fields.indexOf(el) + 1) % fields.length];
      if (!next || next === el) return;
      e.preventDefault();
      next.focus();
    });
  }
}

/** The letter that clicks a button with Alt (BTN-24), if it has one: not on a
 *  Mac, where Option types characters, as in OpenXTalk. */
export const mnemonicOf = (d) => (isMacPlatform() || !(d.mnemonic > 0) ? "" : ([...(d.label ?? "")][d.mnemonic - 1] ?? "").trim());

/** A button's label, its mnemonic underlined. */
function withMnemonic(doc, d) {
  if (!mnemonicOf(d)) return [doc.createTextNode(d.label)];
  const chars = [...d.label];
  const letter = doc.createElement("u");
  letter.textContent = chars[d.mnemonic - 1];
  const text = (from, to) => doc.createTextNode(chars.slice(from, to).join(""));
  return [text(0, d.mnemonic - 1), letter, text(d.mnemonic)];
}

/**
 * BTN-12: the button on a card whose accelKey is this key, with exactly
 * its accelMods held (command, control, option or alt, shift; Command is
 * Control off a Mac, as for menu shortcuts), or null.
 */
export function findAccelButton(root, e) {
  const mac = isMacPlatform();
  const held = new Set();
  if (mac ? e.metaKey : e.ctrlKey) held.add("command");
  if (mac && e.ctrlKey) held.add("control");
  if (e.altKey) held.add("option");
  if (e.shiftKey) held.add("shift");
  const key = String(e.key ?? "").toLowerCase();
  const word = shortcutKey(e);
  // BTN-24
  if (!mac && e.altKey && held.size === 1) {
    for (const b of root.querySelectorAll("[data-mnemonic]")) {
      if (!b.hidden && !b.disabled && b.dataset.mnemonic === key) return b;
    }
  }
  for (const b of root.querySelectorAll("[data-accel-key]")) {
    if (b.hidden || b.disabled || ![key, word].includes(b.dataset.accelKey.toLowerCase())) continue;
    const mods = new Set(
      b.dataset.accelMods
        .toLowerCase()
        .split(",")
        .map((m) => m.trim().replace(/^alt$/, "option").replace(/key$/, ""))
        .filter(Boolean),
    );
    if (mods.size === held.size && [...mods].every((m) => held.has(m))) return b;
  }
  return null;
}

// ----- linked images (MED-9) ---------------------------------------------------

/** The addresses a native app's files were given, once they were read. */
const readyUrls = new WeakMap();

/**
 * Show a picture: one kept in the stack (a data: or blob: address), or the
 * file an image is linked to, found as a player's is: a file a script wrote
 * or the person picked, a file on the disk in a native app, else an address.
 */
function showPicture(el, src, events, filePaths) {
  const url = events.mediaUrl ? events.mediaUrl(src, filePaths) : src;
  if (typeof url === "string") {
    el.src = url;
    return;
  }
  // A native app reads the file first. The next drawings have its address
  // at once, so the image doesn't blink.
  if (readyUrls.has(url)) {
    el.src = readyUrls.get(url);
    return;
  }
  url.then(
    (ready) => {
      readyUrls.set(url, ready);
      el.src = ready;
    },
    (e) => console.error(e),
  );
}

// ----- QuickDraw picture files (IMG-22) ---------------------------------------

/** The PNG shown for each QuickDraw picture file, by its address. */
const pictFiles = new Map();

/** Show a .pict file in an image: fetched once, made PNG by the engine. */
async function showPictFile(el, file, events, filePaths) {
  el.alt = file;
  // The same relative path is another file beside another stack (MED-10).
  const key = `${file}\n${filePaths ?? ""}`;
  if (!pictFiles.has(key)) {
    pictFiles.set(
      key,
      Promise.resolve(events.mediaUrl ? events.mediaUrl(file, filePaths) : file)
        .then((url) => fetch(url))
        .then((r) => (r.ok ? r.arrayBuffer() : null))
        .then((b) => (b ? events.picturePng(new Uint8Array(b)) : null))
        .then((png) => (png ? URL.createObjectURL(new Blob([png], { type: "image/png" })) : ""))
        .catch(() => ""),
    );
  }
  const url = await pictFiles.get(key);
  if (url) el.src = url;
}

// ----- SVG as pixels (DRW-4) ------------------------------------------------

/** What is being drawn, or couldn't be, by image reference. */
const drawing = new Map();

/** Draw an image's SVG as a PNG of its size, and give that to the engine. */
async function drawPixels(doc, ref, { src, width, height }, events) {
  const job = `${width},${height},${src}`;
  if (drawing.get(ref) === job) return;
  drawing.set(ref, job);
  try {
    const picture = new Image();
    picture.src = sizedSvg(src, width, height);
    await picture.decode();
    const canvas = doc.createElement("canvas");
    canvas.width = Math.max(1, Math.round(width));
    canvas.height = Math.max(1, Math.round(height));
    canvas.getContext("2d").drawImage(picture, 0, 0, canvas.width, canvas.height);
    const png = canvas.toDataURL("image/png").split(",")[1];
    events.pixels(ref, { src, width, height, png });
    if (drawing.get(ref) === job) drawing.delete(ref);
  } catch {
    // SVG the browser can't draw: not tried again until it changes.
  }
}

/**
 * The SVG with the size it is drawn at. Without one, browsers disagree on how
 * a canvas draws it. One with a size but no viewBox stretches, as in an <img>.
 */
function sizedSvg(src, width, height) {
  const bytes = Uint8Array.from(atob(src.split(",")[1]), (c) => c.charCodeAt(0));
  const svg = new DOMParser().parseFromString(new TextDecoder().decode(bytes), "image/svg+xml");
  const root = svg.documentElement;
  const [w, h] = ["width", "height"].map((n) => /^\s*([\d.]+)(px)?\s*$/.exec(root.getAttribute(n) ?? "")?.[1]);
  if (!root.hasAttribute("viewBox") && w > 0 && h > 0) {
    root.setAttribute("viewBox", `0 0 ${w} ${h}`);
    root.setAttribute("preserveAspectRatio", "none");
  }
  root.setAttribute("width", width);
  root.setAttribute("height", height);
  return `data:image/svg+xml,${encodeURIComponent(new XMLSerializer().serializeToString(svg))}`;
}

// ----- players and browsers (PRT-11) ----------------------------------------

/** Live players and browsers by container, then by part reference. */
const embeds = new WeakMap();
/** Browser parts' frames by reference, for JavaScript in them. */
const browserFrames = new Map();

/**
 * Put each shown player and browser over its placeholder: create it the
 * first time, update it from its properties, and remove the ones no
 * longer shown. Elements are kept between redraws, so a video goes on
 * playing and a page keeps its state.
 */
export function syncEmbeds(container, events) {
  let live = embeds.get(container);
  if (!live) {
    live = new Map();
    embeds.set(container, live);
    watchMoves(container, events);
  }
  const doc = container.ownerDocument;
  const base = container.getBoundingClientRect();
  const seen = new Set();
  for (const slot of container.querySelectorAll(".xt-embed-slot")) {
    const frame = slot.closest(".xt-window");
    if (!frame || slot.closest("[hidden]")) continue;
    const ref = slot.dataset.ref;
    // A visual effect's copy of the old card has no references: its parts
    // are only a picture, so they get no player or browser (VFX-3).
    if (!ref) continue;
    const spec = JSON.parse(slot.dataset.embed);
    seen.add(ref);
    let item = live.get(ref);
    if (!item || item.kind !== spec.kind) {
      item?.el.remove();
      item = makeEmbed(doc, ref, spec.kind, events);
      live.set(ref, item);
      container.append(item.el);
    }
    updateEmbed(item, spec.props ?? {}, events, spec.filePaths);
    const r = slot.getBoundingClientRect();
    Object.assign(item.el.style, {
      left: `${r.left - base.left + container.scrollLeft}px`,
      top: `${r.top - base.top + container.scrollTop}px`,
      width: `${r.width}px`,
      height: `${r.height}px`,
      zIndex: String(Number(frame.style.zIndex || 0) + 1),
      // It isn't inside the window, so it is cut off at the card here.
      clipPath: clipTo(r, [slot.closest(".xt-card"), frame]),
    });
    // Behind a modal window, or while its card is edited (EDM-3).
    item.el.inert = Boolean(slot.closest("[inert]"));
  }
  for (const [ref, item] of live) {
    if (seen.has(ref)) continue;
    item.el.remove();
    live.delete(ref);
    browserFrames.delete(ref);
    webVideos.delete(item);
  }
  // During a visual effect the cards move, so their placeholders aren't
  // where they will be: hide players and browsers until it has finished,
  // then place them again.
  const moving = (container.getAnimations?.({ subtree: true }) ?? []).filter(
    (a) => !["xt-embed", "xt-selected"].some((c) => a.effect?.target?.classList?.contains(c)),
  );
  for (const item of live.values()) item.el.style.visibility = moving.length ? "hidden" : "";
  if (moving.length && !live.waiting) {
    live.waiting = true;
    Promise.all(moving.map((a) => a.finished.catch(() => {}))).then(() => {
      live.waiting = false;
      syncEmbeds(container, events);
    });
  }
}

/** The clip-path that shows only what of a rect is inside these elements;
 *  what is cut off takes no clicks either. */
function clipTo(r, elements) {
  const cut = { top: 0, right: 0, bottom: 0, left: 0 };
  for (const el of elements) {
    if (!el) continue;
    const e = el.getBoundingClientRect();
    cut.top = Math.max(cut.top, e.top - r.top);
    cut.right = Math.max(cut.right, r.right - e.right);
    cut.bottom = Math.max(cut.bottom, r.bottom - e.bottom);
    cut.left = Math.max(cut.left, e.left - r.left);
  }
  if (!cut.top && !cut.right && !cut.bottom && !cut.left) return "";
  return `inset(${cut.top}px ${cut.right}px ${cut.bottom}px ${cut.left}px)`;
}

/** While a window is dragged or resized, keep its players and browsers on it. */
function watchMoves(container, events) {
  if (typeof MutationObserver === "undefined") return;
  let queued = false;
  new MutationObserver((changes) => {
    if (queued || changes.every((c) => c.target.classList?.contains("xt-embed"))) return;
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      syncEmbeds(container, events);
    });
  }).observe(container, { attributes: true, attributeFilter: ["style"], subtree: true });
}

function makeEmbed(doc, ref, kind, events) {
  const item = { kind, ref, state: {} };
  if (kind === "player") {
    // PLY-5: the media and, under it, our own controller (as QuickTime's
    // and OpenXTalk's), the same in every browser.
    const box = doc.createElement("div");
    box.className = "xt-embed xt-player";
    const video = doc.createElement("video");
    video.className = "xt-player-media";
    video.playsInline = true;
    box.append(video);
    item.el = box;
    item.video = video;
    item.scale = 1000;
    item.wantPaused = true;
    item.bar = playerController(doc, item, events);
    box.append(item.bar.el);
    // PLY-11: with the controller hidden, showBadge puts a small badge at
    // the bottom left; clicking it shows the controller (LiveCode 1.0).
    const badge = doc.createElement("button");
    badge.type = "button";
    badge.className = "xt-player-badge";
    badge.title = "Show the controller";
    badge.textContent = "\u25B6";
    badge.addEventListener("pointerdown", (e) => e.stopPropagation());
    badge.addEventListener("click", (e) => {
      e.stopPropagation();
      events.set(ref, "showController", "true", true);
    });
    box.append(badge);
    const units = (seconds) => Math.round(seconds * item.scale);
    // What the person does with the controls goes to the engine.
    video.addEventListener("play", () => {
      // PLY-4: playSelection plays from the startTime to the endTime.
      const [from, to] = selection(item);
      if (item.playSelection && to > from && (video.currentTime < from || video.currentTime >= to)) video.currentTime = from;
      item.bar.show();
      if (!item.wantPaused) return;
      tellPaused(item, false, events);
      events.send(ref, "playStarted");
    });
    video.addEventListener("pause", () => {
      item.bar.show();
      if (!video.ended) reportTime(item, video, events);
      if (item.wantPaused || video.ended) return;
      tellPaused(item, true, events);
      events.send(ref, "playPaused");
    });
    const ended = () => {
      reportTime(item, video, events);
      item.bar.show();
      tellPaused(item, true, events);
      events.send(ref, "playStopped");
    };
    video.addEventListener("ended", ended);
    // The length, once known (PLY-1), in timeScale units (PLY-4).
    video.addEventListener("loadedmetadata", () => {
      // PLY-8: a live stream has no length; its duration stays empty.
      events.set(ref, "duration", Number.isFinite(video.duration) ? String(units(video.duration)) : "");
      reportMedia(item, video, events);
      item.bar.show();
    });
    // How far it can play (loadedTime, PLY-4).
    video.addEventListener("progress", () => {
      // A stream's is the end of what it still holds (PLY-8).
      const b = Number.isFinite(video.duration) ? video.buffered : video.seekable;
      if (b.length) {
        const loaded = units(b.end(b.length - 1));
        if (loaded !== item.loaded) events.set(ref, "loadedTime", String((item.loaded = loaded)));
      }
      item.bar.show();
    });
    // Callbacks: each message whose time playing has just passed; and the
    // end of the selection, when only it plays.
    video.addEventListener("timeupdate", () => {
      const now = video.currentTime;
      const last = item.lastTime ?? now;
      item.lastTime = now;
      item.bar.show();
      const [from, to] = selection(item);
      if (item.playSelection && to > from && now >= to && !video.paused) {
        video.pause();
        video.currentTime = to;
        ended();
        return;
      }
      // Chrome tells of sound only once some has played.
      if (!item.media?.includes("audio")) reportMedia(item, video, events);
      if (now < last) return; // a seek backwards: nothing passed
      for (const [time, message] of item.callbacks ?? []) {
        const at = time / item.scale;
        if (at > last && at <= now) events.send(ref, message);
      }
    });
  } else if (kind === "webvideo") {
    // PLY-9: the site's own player, with its own controls. It needs its
    // scripts and its own storage (it is another origin, so that reaches
    // nothing of this page).
    const frame = doc.createElement("iframe");
    frame.className = "xt-embed xt-web-video";
    frame.setAttribute("sandbox", "allow-scripts allow-same-origin allow-presentation allow-popups");
    frame.setAttribute("allow", "autoplay; encrypted-media; fullscreen; picture-in-picture");
    frame.allowFullscreen = true;
    frame.addEventListener("load", () => siteHello(item));
    item.el = frame;
    item.scale = 1000;
    item.wantPaused = true;
    item.events = events;
    webVideos.add(item);
    listenToSites(doc.defaultView);
  } else {
    const frame = doc.createElement("iframe");
    frame.className = "xt-embed xt-browser-frame";
    // Its own sandboxed page: scripts run there, but it can't reach this
    // page, its storage, or the stack (5.19).
    frame.setAttribute("sandbox", "allow-scripts allow-forms allow-popups");
    frame.addEventListener("load", () => events.send(ref, "browserDocumentLoadComplete", [item.state.url ?? ""]));
    item.el = frame;
    browserFrames.set(ref, frame);
  }
  return item;
}

function updateEmbed(item, props, events, filePaths) {
  const el = item.el;
  const st = item.state;
  const changed = (key, value) => {
    if (st[key] === value) return false;
    st[key] = value;
    return true;
  };
  if (item.kind === "player") {
    const video = item.video;
    const file = String(props.filename ?? "");
    const newFile = changed("filename", file);
    if (newFile) {
      const src = events.mediaUrl ? events.mediaUrl(file, filePaths) : file;
      // A native app reads the file first (STA-5), then it plays.
      st.loading = file !== "" && typeof src !== "string";
      if (file && !st.loading) video.src = src;
      else video.removeAttribute("src");
      if (st.loading) {
        const ready = (url) => {
          if (st.filename !== file) return;
          st.loading = false;
          video.src = url;
          if (!item.wantPaused) video.play()?.catch?.(() => tellPaused(item, true, events));
        };
        src.then(ready, (e) => console.error(e));
      }
    }
    // PLY-4: times are counted in the timeScale's intervals a second.
    const scale = Number(props.timescale ?? 1000);
    item.scale = Number.isFinite(scale) && scale > 0 ? scale : 1000;
    item.start = Number(props.starttime ?? 0) || 0;
    item.end = Number(props.endtime ?? 0) || 0;
    item.playSelection = isTrue(props.playselection);
    item.showSelection = isTrue(props.showselection);
    const shown = props.showcontroller === undefined ? true : isTrue(props.showcontroller);
    el.classList.toggle("xt-player-bare", !shown);
    el.classList.toggle("xt-player-badged", !shown && isTrue(props.showbadge));
    // PLY-10: mirrored flips the picture left to right (LiveCode 6.7).
    video.classList.toggle("xt-player-mirrored", isTrue(props.mirrored));
    video.controls = false;
    video.loop = isTrue(props.looping);
    const loud = Number(props.playloudness ?? 100);
    if (Number.isFinite(loud)) video.volume = Math.min(1, Math.max(0, loud / 100));
    const rate = Number(props.playrate ?? 1);
    if (Number.isFinite(rate) && rate > 0) video.playbackRate = rate;
    const time = Number(props.currenttime ?? 0);
    if (changed("time", time) && Number.isFinite(time)) video.currentTime = time / item.scale;
    if (changed("callbacks", String(props.callbacks ?? ""))) item.callbacks = parseCallbacks(st.callbacks);
    const paused = props.paused === undefined ? true : isTrue(props.paused);
    // Only when the engine's value changes, or the file does. A person's
    // click starts the video before the browser tells of it (its "play"
    // event), and a redraw in between still has the old value: made to
    // match it, the player would stop, tell so, and start again, without end.
    if (changed("paused", paused) || newFile) {
      item.wantPaused = paused;
      if (paused && !video.paused) video.pause();
      // Browsers start playing only after the person has used the page (a
      // click); if one refuses, the player is paused again, truthfully.
      if (!paused && video.paused && file && !st.loading) video.play()?.catch?.(() => tellPaused(item, true, events));
    }
    item.bar.show();
  } else if (item.kind === "webvideo") {
    updateWebVideo(item, props, events);
  } else {
    const html = String(props.htmltext ?? "");
    const url = String(props.url ?? "");
    if (changed("page", `${html}\u0000${url}`)) {
      st.url = url;
      if (html) {
        // A receiver first, so do ... as javascript in this part works.
        el.srcdoc = RECEIVER + html;
      } else {
        el.removeAttribute("srcdoc");
        if (url) el.src = url;
        else el.removeAttribute("src");
      }
    }
  }
}

/**
 * PLY-9 (maintainer, 2026-12-22): the video sites a webVideo plays from,
 * each through its own documented embedding interface, by messages to its
 * frame: YouTube's IFrame Player API (the privacy-enhanced
 * youtube-nocookie.com embed), Vimeo's Player API, and Dailymotion's
 * embed API. `videoSite` reads a page's address: the site, the video's id,
 * the address of its embedded player, and the origins its messages come
 * from. Null for an address none of them has.
 */
export function videoSite(address, origin = "") {
  let u;
  try {
    u = new URL(String(address).trim());
  } catch {
    return null;
  }
  if (!/^https?:$/.test(u.protocol)) return null;
  const host = u.hostname.toLowerCase().replace(/^(www\.|m\.)/, "");
  const path = u.pathname.split("/").filter(Boolean);
  const own = /^https?:\/\//.test(origin) ? `&origin=${encodeURIComponent(origin)}` : "";
  if (["youtube.com", "youtube-nocookie.com", "youtu.be", "music.youtube.com"].includes(host)) {
    let id = host === "youtu.be" ? path[0] : u.searchParams.get("v");
    if (!id && ["embed", "shorts", "live", "v"].includes(path[0])) id = path[1];
    if (!/^[\w-]{11}$/.test(id ?? "")) return null;
    return {
      site: "youtube",
      id,
      embed: `https://www.youtube-nocookie.com/embed/${id}?enablejsapi=1&playsinline=1&rel=0${own}`,
      origins: ["https://www.youtube-nocookie.com", "https://www.youtube.com"],
    };
  }
  if (host === "vimeo.com" || host === "player.vimeo.com") {
    const at = path.findIndex((p) => /^\d+$/.test(p));
    if (at < 0) return null;
    const id = path[at];
    // A private link's hash: vimeo.com/123/abc, or ?h=abc.
    const hash = u.searchParams.get("h") ?? (/^[0-9a-f]+$/i.test(path[at + 1] ?? "") ? path[at + 1] : null);
    return {
      site: "vimeo",
      id,
      embed: `https://player.vimeo.com/video/${id}?api=1${hash ? `&h=${hash}` : ""}`,
      origins: ["https://player.vimeo.com"],
    };
  }
  if (host === "dailymotion.com" || host === "dai.ly") {
    const raw = host === "dai.ly" ? path[0] : path.includes("video") ? path[path.indexOf("video") + 1] : null;
    // A page's address may carry the title after the id: x7tgad0_title.
    const id = String(raw ?? "").split("_")[0];
    if (!/^[a-z0-9]+$/i.test(id)) return null;
    return {
      site: "dailymotion",
      id,
      embed: `https://www.dailymotion.com/embed/video/${id}?api=postMessage${own}`,
      origins: ["https://www.dailymotion.com"],
    };
  }
  return null;
}

/**
 * PLY-9: a message from a site's player, read as what happened:
 * `{ ready }`, `{ state: "playing" | "paused" | "ended" }`, `{ time }`
 * (seconds played), `{ duration }`, or several. Null for anything else.
 */
export function siteEvent(site, data) {
  let m = data;
  if (typeof m === "string") {
    try {
      m = JSON.parse(m);
    } catch {
      // Dailymotion's: "event=timeupdate&time=12.5".
      m = Object.fromEntries(new URLSearchParams(m));
    }
  }
  if (!m || typeof m !== "object") return null;
  const out = {};
  const num = (v) => (v === undefined || v === null || v === "" || !Number.isFinite(Number(v)) ? undefined : Number(v));
  if (site === "youtube") {
    // YouTube's states: 1 playing, 2 paused, 0 ended.
    const states = { 1: "playing", 2: "paused", 0: "ended" };
    if (m.event === "onReady" || m.event === "initialDelivery") out.ready = true;
    if (m.event === "onStateChange") out.state = states[m.info];
    if (m.event === "infoDelivery" || m.event === "initialDelivery") {
      const info = m.info ?? {};
      if (info.playerState !== undefined) out.state = states[info.playerState];
      out.time = num(info.currentTime);
      out.duration = num(info.duration);
    }
  } else if (site === "vimeo") {
    const d = m.data ?? {};
    if (m.event === "ready") out.ready = true;
    if (m.event === "play" || m.event === "playing") out.state = "playing";
    if (m.event === "pause") out.state = "paused";
    if (m.event === "ended" || m.event === "finish") out.state = "ended";
    if (["timeupdate", "playProgress", "play", "pause", "ended", "seeked"].includes(m.event)) {
      out.time = num(d.seconds);
      out.duration = num(d.duration);
    }
    if (m.method === "getDuration") out.duration = num(m.value);
  } else if (site === "dailymotion") {
    if (m.event === "apiready") out.ready = true;
    if (m.event === "play" || m.event === "playing") out.state = "playing";
    if (m.event === "pause") out.state = "paused";
    if (m.event === "end" || m.event === "video_end") out.state = "ended";
    if (m.event === "timeupdate" || m.event === "seeked") out.time = num(m.time);
    if (m.event === "durationchange") out.duration = num(m.duration);
  }
  for (const k of Object.keys(out)) if (out[k] === undefined) delete out[k];
  return Object.keys(out).length ? out : null;
}

/**
 * PLY-9: a command for a site's player as the message (or messages) its
 * embedding interface reads: "play", "pause", "seek" (seconds), "volume"
 * (0 to 1), "rate"; and "listen", which asks it to tell what happens.
 * Null when the site has no such command.
 */
export function siteCommand(site, what, value) {
  if (site === "youtube") {
    if (what === "listen") return JSON.stringify({ event: "listening", id: 1, channel: "widget" });
    const call = {
      play: ["playVideo", []],
      pause: ["pauseVideo", []],
      seek: ["seekTo", [value, true]],
      volume: ["setVolume", [Math.round(value * 100)]],
      rate: ["setPlaybackRate", [value]],
    }[what];
    return call ? JSON.stringify({ event: "command", func: call[0], args: call[1], id: 1, channel: "widget" }) : null;
  }
  if (site === "vimeo") {
    if (what === "listen") {
      return ["play", "pause", "ended", "timeupdate"]
        .map((e) => JSON.stringify({ method: "addEventListener", value: e }))
        .concat(JSON.stringify({ method: "getDuration" }));
    }
    const method = { play: "play", pause: "pause", seek: "setCurrentTime", volume: "setVolume", rate: "setPlaybackRate" }[what];
    if (!method) return null;
    return JSON.stringify(what === "play" || what === "pause" ? { method } : { method, value });
  }
  if (site === "dailymotion") {
    if (what === "listen") return null; // it tells by itself once its api is ready
    const command = { play: "play", pause: "pause", seek: "seek", volume: "volume" }[what];
    if (!command) return null;
    return JSON.stringify(what === "play" || what === "pause" ? { command, parameters: [] } : { command, parameters: [value] });
  }
  return null;
}

const webVideos = new Set();
const sitesHeard = new WeakSet();

/** One listener a window for the sites' messages, matched to the player
 *  frame they came from and checked against its site's origins. */
function listenToSites(win) {
  if (!win || sitesHeard.has(win)) return;
  sitesHeard.add(win);
  win.addEventListener("message", (e) => {
    for (const item of webVideos) {
      if (item.el.contentWindow !== e.source || !item.site?.origins.includes(e.origin)) continue;
      const ev = siteEvent(item.site.site, e.data);
      if (ev) siteHappened(item, ev);
    }
  });
}

/** Send a command to a webVideo's site, as its interface reads it. */
function tellSite(item, what, value) {
  const win = item.el.contentWindow;
  if (!win || !item.site) return;
  const sent = siteCommand(item.site.site, what, value);
  for (const m of [sent].flat()) if (m) win.postMessage(m, item.site.origins[0]);
}

/** Once the site's page has loaded: ask it to tell what happens. */
function siteHello(item) {
  if (!item.site) return;
  tellSite(item, "listen");
  // YouTube answers "listening" only once it is ready: ask again soon.
  if (item.site.site === "youtube") setTimeout(() => !item.ready && tellSite(item, "listen"), 500);
}

/** What a site's player did, to the engine, as a player's would. */
function siteHappened(item, ev) {
  const events = item.events;
  const ref = item.ref;
  if (ev.ready && !item.ready) {
    item.ready = true;
    // What a script set before the site was ready.
    tellSite(item, "volume", item.loudness);
    if (item.rate !== 1) tellSite(item, "rate", item.rate);
    if (item.seekTo) tellSite(item, "seek", item.seekTo);
    if (!item.wantPaused) tellSite(item, "play");
  }
  if (ev.duration !== undefined && ev.duration > 0) {
    const d = String(Math.round(ev.duration * item.scale));
    if (d !== item.duration) events.set(ref, "duration", (item.duration = d));
  }
  if (ev.time !== undefined) {
    const last = item.time ?? ev.time;
    item.time = ev.time;
    // Callbacks, as a player sends them (PLY-1).
    if (ev.time > last) {
      for (const [time, message] of item.callbacks ?? []) {
        const at = time / item.scale;
        if (at > last && at <= ev.time) events.send(ref, message);
      }
    }
  }
  const report = () => {
    if (item.time === undefined) return;
    const t = Math.round(item.time * item.scale);
    item.state.time = t; // so the redraw doesn't seek to it again
    events.set(ref, "currentTime", String(t));
  };
  if (ev.state === "playing" && item.wantPaused) {
    item.wantPaused = false;
    events.set(ref, "paused", "false");
    events.send(ref, "playStarted");
  } else if (ev.state === "paused" && !item.wantPaused) {
    item.wantPaused = true;
    report();
    events.set(ref, "paused", "true");
    events.send(ref, "playPaused");
  } else if (ev.state === "ended") {
    if (item.looping) {
      tellSite(item, "seek", 0);
      tellSite(item, "play");
      return;
    }
    item.wantPaused = true;
    report();
    events.set(ref, "paused", "true");
    events.send(ref, "playStopped");
  }
}

/** PLY-9: a webVideo's properties, to its site's player. */
function updateWebVideo(item, props, events) {
  const el = item.el;
  const st = item.state;
  // Web addresses need user level 6 (URL-3); the redraw notes the level.
  const level = el.parentElement?.dataset?.userLevel;
  const allowed = Number(level ?? 6) >= 6;
  const file = String(props.filename ?? "");
  const scale = Number(props.timescale ?? 1000);
  item.scale = Number.isFinite(scale) && scale > 0 ? scale : 1000;
  if (st.filename !== file || st.allowed !== allowed) {
    st.filename = file;
    st.allowed = allowed;
    item.ready = false;
    item.time = undefined;
    item.duration = undefined;
    const origin = el.ownerDocument.defaultView?.location?.origin ?? "";
    item.site = file ? videoSite(file, origin) : null;
    el.removeAttribute("src");
    el.removeAttribute("srcdoc");
    const note = (text) => {
      el.srcdoc = `<body style="margin:0;display:grid;place-items:center;height:100vh;background:#222;color:#ccc;font:12px system-ui,sans-serif;text-align:center">${text}</body>`;
    };
    if (!file) note("");
    else if (!item.site) {
      note("Not a page of a video site this part knows (YouTube, Vimeo, Dailymotion).");
      events.send(item.ref, "playerError", ["not a video site's page"]);
    } else if (!allowed) note("Web addresses need user level 6.");
    else el.src = item.site.embed;
  }
  item.looping = isTrue(props.looping);
  const calls = String(props.callbacks ?? "");
  if (st.callbacks !== calls) item.callbacks = parseCallbacks((st.callbacks = calls));
  const loud = Number(props.playloudness ?? 100);
  const volume = Number.isFinite(loud) ? Math.min(1, Math.max(0, loud / 100)) : 1;
  if (volume !== item.loudness) {
    item.loudness = volume;
    if (item.ready) tellSite(item, "volume", volume);
  }
  const rate = Number(props.playrate ?? 1);
  const r = Number.isFinite(rate) && rate > 0 ? rate : 1;
  if (r !== item.rate) {
    item.rate = r;
    if (item.ready) tellSite(item, "rate", r);
  }
  const time = Number(props.currenttime ?? 0);
  if (st.time !== time && Number.isFinite(time)) {
    st.time = time;
    item.seekTo = time / item.scale;
    if (item.ready) tellSite(item, "seek", item.seekTo);
  }
  const paused = props.paused === undefined ? true : isTrue(props.paused);
  if (paused !== item.wantPaused) {
    item.wantPaused = paused;
    if (item.ready) tellSite(item, paused ? "pause" : "play");
  }
}

/** Tell the engine that the player paused or plays by itself, or by the
 *  person, so the redraw doesn't do it again (PLY-1). */
function tellPaused(item, paused, events) {
  item.wantPaused = paused;
  item.state.paused = paused;
  events.set(item.ref, "paused", String(paused));
}

/** Where playing stopped, for the player's currentTime (PLY-1), in its
 *  timeScale's units (PLY-4). */
function reportTime(item, video, events) {
  const t = Math.round(video.currentTime * item.scale);
  item.state.time = t; // so the redraw doesn't seek to it again
  events.set(item.ref, "currentTime", String(t));
}

/**
 * PLY-8 (maintainer, 2026-12-22): the times the scrubber spans, in
 * seconds, and whether the media is a live stream. A file spans its
 * length; a stream, which has none, the part the browser still holds
 * (its seekable range), so what has played can be gone back to, up to the
 * live edge. Null while nothing is known.
 */
export function mediaSpan(video) {
  const d = video.duration;
  if (Number.isFinite(d) && d > 0) return { from: 0, to: d, live: false };
  const held = video.seekable;
  if (d === Infinity && held?.length) return { from: held.start(0), to: held.end(held.length - 1), live: true };
  if (d === Infinity) return { from: video.currentTime, to: video.currentTime, live: true };
  return null;
}

/**
 * PLY-7: the kinds of media the player has (mediaTypes, "video" and
 * "audio", by commas) and how many (trackCount), as far as the browser
 * says: Safari and Firefox list audio tracks; Chrome counts the sound it
 * has decoded, so it tells of sound once some has played. A file with no
 * picture is sound.
 */
function reportMedia(item, video, events) {
  const kinds = [];
  if (video.videoWidth > 0) kinds.push("video");
  const sound = (video.audioTracks?.length ?? 0) > 0 || video.mozHasAudio || (video.webkitAudioDecodedByteCount ?? 0) > 0 || (kinds.length === 0 && video.readyState > 0);
  if (sound) kinds.push("audio");
  const text = kinds.join(",");
  if (text === item.media) return;
  item.media = text;
  events.set(item.ref, "mediaTypes", text);
  events.set(item.ref, "trackCount", String(kinds.length));
}

/** The player's selection in seconds: from its startTime to its endTime;
 *  [0, 0] when it has none. */
function selection(item) {
  const from = item.start / item.scale;
  const to = item.end / item.scale;
  return to > from ? [from, to] : [0, 0];
}

const PLAY_ICON = "M4,2 L13,8 L4,14 Z";
const PAUSE_ICON = "M4,2 H7 V14 H4 Z M9,2 H12 V14 H9 Z";
const SOUND_ICON = "M2,6 H5 L9,2 V14 L5,10 H2 Z M11,5 Q13,8 11,11 L12,12 Q15,8 12,4 Z";
const MUTED_ICON = "M2,6 H5 L9,2 V14 L5,10 H2 Z M11,6 L15,10 M15,6 L11,10";
const BACK_ICON = "M2,2 H4 V14 H2 Z M14,2 L5,8 L14,14 Z";
const FORWARD_ICON = "M12,2 H14 V14 H12 Z M2,2 L11,8 L2,14 Z";

/**
 * PLY-5 (maintainer, 2026-12-22): a player's controller, as QuickTime's
 * and OpenXTalk's: sound, play and pause, the scrubber (what has loaded,
 * the selection when showSelection is true, and the playhead to drag),
 * and a frame back and forward. A drag of the playhead sends
 * currentTimeChanged; with Shift, and showSelection, it selects
 * (startTime and endTime), sending selectionChanged.
 */
function playerController(doc, item, events) {
  const video = () => item.video;
  const bar = doc.createElement("div");
  bar.className = "xt-player-bar";
  const icon = (d) => `<svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true"><path d="${d}" fill="currentColor" stroke="currentColor" stroke-width="${d === MUTED_ICON ? 1.5 : 0}"/></svg>`;
  // Only when it changes: this is drawn every frame while it plays, and a
  // press on an icon replaced before the release isn't a click.
  const shownIcons = new Map();
  const setIcon = (b, d) => {
    if (shownIcons.get(b) === d) return;
    shownIcons.set(b, d);
    b.innerHTML = icon(d);
  };
  const button = (label, d, act) => {
    const b = doc.createElement("button");
    b.type = "button";
    b.className = "xt-player-button";
    b.setAttribute("aria-label", label);
    b.title = label;
    setIcon(b, d);
    b.addEventListener("pointerdown", (e) => e.stopPropagation());
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      act(e);
    });
    bar.append(b);
    return b;
  };
  const units = (seconds) => Math.round(seconds * item.scale);
  const moved = () => {
    reportTime(item, video(), events);
    events.send(item.ref, "currentTimeChanged", [String(units(video().currentTime))]);
  };
  const sound = button("Sound", SOUND_ICON, () => {
    const v = video();
    v.muted = !v.muted;
    events.set(item.ref, "playLoudness", String(v.muted ? 0 : Math.round(v.volume * 100) || 100));
    show();
  });
  const play = button("Play", PLAY_ICON, () => {
    const v = video();
    if (v.paused) v.play()?.catch?.(() => {});
    else v.pause();
  });
  const track = doc.createElement("div");
  track.className = "xt-player-track";
  const loaded = doc.createElement("div");
  loaded.className = "xt-player-loaded";
  const chosen = doc.createElement("div");
  chosen.className = "xt-player-selection";
  const head = doc.createElement("div");
  head.className = "xt-player-head";
  track.append(loaded, chosen, head);
  bar.append(track);
  // PLY-8: a live stream's edge; a click goes back to it.
  const live = doc.createElement("button");
  live.type = "button";
  live.className = "xt-player-live";
  live.textContent = "LIVE";
  live.title = "Go to the live edge";
  live.hidden = true;
  live.addEventListener("pointerdown", (e) => e.stopPropagation());
  live.addEventListener("click", (e) => {
    e.stopPropagation();
    const span = mediaSpan(video());
    if (span?.live) {
      video().currentTime = span.to;
      moved();
    }
  });
  bar.append(live);
  const step = (by) => {
    const v = video();
    const span = mediaSpan(v);
    if (!span) return;
    v.pause();
    v.currentTime = Math.min(span.to, Math.max(span.from, v.currentTime + by));
    moved();
    show();
  };
  // A frame: browsers don't say a video's rate, so a thirtieth of a second.
  button("Step back", BACK_ICON, () => step(-1 / 30));
  button("Step forward", FORWARD_ICON, () => step(1 / 30));
  const timeAt = (e) => {
    const r = track.getBoundingClientRect();
    const f = Math.min(1, Math.max(0, (e.clientX - r.left) / (r.width || 1)));
    const span = mediaSpan(video()) ?? { from: 0, to: 0 };
    return span.from + f * (span.to - span.from);
  };
  track.addEventListener("pointerdown", (e) => {
    const span = mediaSpan(video());
    if (e.button !== 0 || !span || span.to <= span.from) return;
    e.preventDefault();
    e.stopPropagation();
    track.setPointerCapture?.(e.pointerId);
    const selecting = e.shiftKey && item.showSelection;
    const from = timeAt(e);
    const follow = (m) => {
      const t = timeAt(m);
      if (selecting) {
        item.start = units(Math.min(from, t));
        item.end = units(Math.max(from, t));
      } else video().currentTime = t;
      show();
    };
    follow(e);
    const up = (u) => {
      track.removeEventListener("pointermove", follow);
      track.removeEventListener("pointerup", up);
      track.removeEventListener("pointercancel", up);
      follow(u);
      if (selecting) {
        events.set(item.ref, "startTime", String(item.start));
        events.set(item.ref, "endTime", String(item.end));
        events.send(item.ref, "selectionChanged");
      } else moved();
    };
    track.addEventListener("pointermove", follow);
    track.addEventListener("pointerup", up);
    track.addEventListener("pointercancel", up);
  });
  // Shown again as playing goes on, at most once a frame.
  let waiting = false;
  const draw = () => {
    waiting = false;
    const v = video();
    const span = mediaSpan(v);
    const known = !!span && span.to > span.from;
    const length = known ? span.to - span.from : 1;
    const at = (t) => `${(known ? Math.min(1, Math.max(0, (t - span.from) / length)) : 0) * 100}%`;
    head.style.left = at(v.currentTime);
    // A stream holds all it spans; a file shows what has loaded.
    if (span?.live) loaded.style.width = "100%";
    else loaded.style.width = known && v.buffered.length ? at(v.buffered.end(v.buffered.length - 1)) : "0%";
    live.hidden = !span?.live;
    live.classList.toggle("xt-player-at-edge", !!span?.live && span.to - v.currentTime < 2);
    const [from, to] = selection(item);
    chosen.hidden = !(item.showSelection && to > from) || !!span?.live;
    chosen.style.left = at(from);
    chosen.style.width = known ? `${((to - from) / length) * 100}%` : "0%";
    setIcon(play, v.paused ? PLAY_ICON : PAUSE_ICON);
    play.setAttribute("aria-label", v.paused ? "Play" : "Pause");
    play.title = v.paused ? "Play" : "Pause";
    setIcon(sound, v.muted ? MUTED_ICON : SOUND_ICON);
    if (!v.paused) show();
  };
  const show = () => {
    if (waiting) return;
    waiting = true;
    (doc.defaultView?.requestAnimationFrame ?? setTimeout)(draw);
  };
  return { el: bar, show };
}


/** "2.5,showTitle" lines as [seconds, message] pairs; bad lines are skipped. */
export function parseCallbacks(text) {
  const out = [];
  for (const line of String(text).split(/\r?\n/)) {
    const at = line.indexOf(",");
    const time = Number(line.slice(0, at));
    const message = line.slice(at + 1).trim();
    if (at > 0 && Number.isFinite(time) && message) out.push([time, message]);
  }
  return out;
}

/**
 * Put in front of a browser part's htmlText: it runs the code sent with
 * postMessage and sends back its value as text, or the error.
 */
const RECEIVER =
  "<script>addEventListener('message',async(e)=>{const m=e.data;if(!m||m.xtRun===undefined)return;" +
  "const t=(v)=>v==null?'':typeof v==='string'?v:typeof v==='object'?JSON.stringify(v):String(v);" +
  "try{const v=await(0,eval)(m.code);e.source.postMessage({xtDone:m.xtRun,value:t(v)},'*')}" +
  "catch(x){e.source.postMessage({xtDone:m.xtRun,error:String((x&&x.message)||x)},'*')}});" +
  // A field's htmlText gives sizes in pixels, but HTML's own <font size>
  // stops at 7, so larger ones become CSS sizes (STY-4).
  "addEventListener('DOMContentLoaded',()=>{for(const f of document.querySelectorAll('font[size]')){" +
  "const n=Number(f.getAttribute('size'));if(n>7)f.style.fontSize=n+'px'}});" +
  // A link to a place in the page (#name) would go to the part's
  // surrounding page's address, as a page given as text has none of its
  // own, and leave the part blank: it scrolls to the place instead (PRT-15).
  "addEventListener('click',(e)=>{const a=e.target.closest&&e.target.closest('a[href^=\"#\"]');if(!a)return;" +
  "e.preventDefault();const n=decodeURIComponent(a.getAttribute('href').slice(1));" +
  "const to=n?document.getElementById(n)||document.getElementsByName(n)[0]:document.body;to&&to.scrollIntoView()});<" +
  "/script>";

let nextRun = 1;
const waitingRuns = new Map();
let listening = false;

/**
 * `do tJS as javascript in browser "x"` (PRT-11): run in that part's page
 * and give back the value as text. Only pages given by htmlText carry the
 * receiver; a page from a web address can't be reached (the same-origin
 * rule), so that is an error after a short wait.
 */
export function runInBrowserPart(ref, code) {
  const frame = browserFrames.get(ref);
  if (!frame?.contentWindow) return Promise.reject(new Error("That browser part isn't showing"));
  if (!listening) {
    listening = true;
    addEventListener("message", (e) => {
      const m = e.data;
      const waiting = m && waitingRuns.get(m.xtDone);
      if (!waiting) return;
      waitingRuns.delete(m.xtDone);
      if (m.error !== undefined) waiting.reject(new Error(m.error));
      else waiting.resolve(m.value);
    });
  }
  return new Promise((resolve, reject) => {
    const id = nextRun++;
    waitingRuns.set(id, { resolve, reject });
    frame.contentWindow.postMessage({ xtRun: id, code }, "*");
    setTimeout(() => {
      if (waitingRuns.delete(id)) {
        reject(new Error("The page in that browser part doesn't take scripts: only a page given by its htmlText does"));
      }
    }, 3000);
  });
}

// ----- keys (KEY-4, KEY-6 to KEY-9) ------------------------------------------

/**
 * A key's code for `the keysDown` (KEY-4) and rawKeyDown (KEY-6): a
 * character key gives its character's number (lowercase), other keys the
 * X11 keysyms LiveCode and OpenXTalk report (Escape 65307, F1 65470).
 */
const SPECIAL_KEYS = {
  ShiftLeft: 65505, ShiftRight: 65506, ControlLeft: 65507, ControlRight: 65508,
  MetaLeft: 65511, MetaRight: 65512, AltLeft: 65513, AltRight: 65514, CapsLock: 65509,
  Enter: 65293, NumpadEnter: 65421, Escape: 65307, Backspace: 65288, Tab: 65289, Delete: 65535,
  ArrowLeft: 65361, ArrowUp: 65362, ArrowRight: 65363, ArrowDown: 65364,
  Home: 65360, End: 65367, PageUp: 65365, PageDown: 65366, Insert: 65379,
  F1: 65470, F2: 65471, F3: 65472, F4: 65473, F5: 65474, F6: 65475,
  F7: 65476, F8: 65477, F9: 65478, F10: 65479, F11: 65480, F12: 65481,
  F13: 65482, F14: 65483, F15: 65484,
};

/**
 * Messages added for FN-4: sent only when something on the message path
 * handles them (EVT-12, and no flooding), so a stack without them keeps
 * the browser's own behavior for the key.
 */
export const QUIET_KEYS = new Set(["escapeKey", "functionKey", "enterKey", "enterInField", "keyUp", "rawKeyUp"]);

/**
 * The message a key sends, besides rawKeyDown, as [message, args], or null
 * (KEY-2, KEY-8, KEY-9). `inField`: Return and Enter in a field send
 * returnInField and enterInField; Enter is the keypad's Enter key.
 */
export function keyMessage(e, inField) {
  const arrows = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" };
  if (arrows[e.key]) return ["arrowKey", [arrows[e.key]]];
  if (e.key === "Enter") {
    const enter = e.code === "NumpadEnter";
    if (inField) return [enter ? "enterInField" : "returnInField", []];
    return [enter ? "enterKey" : "returnKey", []];
  }
  if (e.key === "Escape") return ["escapeKey", []];
  const fn = /^F([1-9]|1[0-5])$/.exec(e.key);
  if (fn) return ["functionKey", [fn[1]]];
  // In edit mode they delete what is selected (EDM-10).
  if (e.key === "Backspace") return ["backspaceKey", []];
  if (e.key === "Delete") return ["deleteKey", []];
  if (e.key.length === 1) return ["keyDown", [e.key]];
  return null;
}

/** What letting go of a key sends: rawKeyUp, and keyUp for a character (KEY-7). */
export function keyUpMessages(e) {
  const out = [];
  const code = keyCode(e);
  if (code > 0) out.push(["rawKeyUp", [String(code)]]);
  if (e.key?.length === 1) out.push(["keyUp", [e.key]]);
  return out;
}

export function keyCode(e) {
  if (SPECIAL_KEYS[e.code]) return SPECIAL_KEYS[e.code];
  if (e.key?.length === 1) return e.key.toLowerCase().codePointAt(0);
  return 0;
}
