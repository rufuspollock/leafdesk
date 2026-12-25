// Quote cards: a note drawn as a 1200x630 picture, in the reading page's own type.
// Kept apart from page.js, which only asks for a card and passes on the picture.
window.leafdeskCard = (() => {
  "use strict";
  const W = 1200,
    H = 630,
    SCALE = 2,
    PAD = 96;
  // Deep, quiet grounds. Each book always gets the same one, so its cards belong together.
  const GROUNDS = ["#24366F", "#23443A", "#6A2632", "#2F3A46", "#5B4520", "#462B4C", "#1F4D58"];
  const PAPER = "#FBFBF8";

  function ground(title) {
    let h = 0;
    for (const c of title || "") h = (h * 31 + c.codePointAt(0)) >>> 0;
    return GROUNDS[h % GROUNDS.length];
  }
  // Markdown down to its words: the card shows the comment, not its markup.
  function plain(md) {
    return (md || "")
      .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
      .replace(/[*_`~#>]+/g, "")
      .replace(/\s+/g, " ")
      .trim();
  }
  function lines(ctx, text, width) {
    const words = text.split(/\s+/).filter(Boolean),
      out = [];
    let line = "";
    for (const w of words) {
      const next = line ? line + " " + w : w;
      if (line && ctx.measureText(next).width > width) {
        out.push(line);
        line = w;
      } else line = next;
    }
    if (line) out.push(line);
    return out;
  }
  // The longest fit of `text` in `maxLines` lines, cut at a word with an ellipsis.
  function clip(ctx, text, width, maxLines) {
    let all = lines(ctx, text, width);
    if (all.length <= maxLines) return all;
    all = all.slice(0, maxLines);
    let last = all[maxLines - 1];
    while (last && ctx.measureText(last + "…").width > width) last = last.replace(/\s*\S+$/, "");
    all[maxLines - 1] = last.replace(/[\s,;:.—–-]+$/, "") + "…";
    return all;
  }
  function family(variable, fallback) {
    const v = getComputedStyle(document.documentElement).getPropertyValue(variable).trim();
    return v || fallback;
  }
  // The page outline with its margin rule, as on the app's icon.
  function mark(ctx, x, y, size, colour) {
    const w = size * 0.76,
      t = size * 0.09;
    ctx.save();
    ctx.strokeStyle = colour;
    ctx.lineWidth = t;
    ctx.beginPath();
    ctx.roundRect(x + t / 2, y + t / 2, w - t, size - t, size * 0.05);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(x + w * 0.67, y + t / 2);
    ctx.lineTo(x + w * 0.67, y + size - t / 2);
    ctx.stroke();
    ctx.restore();
  }

  // {quote, comment, title, authors, mark} -> a canvas at twice the card's size.
  async function draw({ quote, comment, title, authors, mark: branded = true }) {
    const read = family("--read", "Literata, Georgia, serif"),
      ui = family("--ui", "'Source Sans 3', sans-serif");
    await Promise.all(
      [`64px ${read}`, `italic 26px ${read}`, `28px ${ui}`, `600 22px ${ui}`].map((f) =>
        document.fonts.load(f).catch(() => {}),
      ),
    );
    const canvas = document.createElement("canvas");
    canvas.width = W * SCALE;
    canvas.height = H * SCALE;
    const ctx = canvas.getContext("2d");
    ctx.scale(SCALE, SCALE);
    ctx.fillStyle = ground(title);
    ctx.fillRect(0, 0, W, H);
    ctx.textBaseline = "alphabetic";

    const width = W - PAD * 2,
      foot = H - 78,
      words = (quote || "").replace(/\s+/g, " ").trim().replace(/^["“”']+|["“”']+$/g, ""),
      said = plain(comment);

    // The comment first, so the quote knows how much room it has.
    ctx.font = `27px ${ui}`;
    const sayLines = said ? clip(ctx, said, width, 2) : [],
      sayHeight = sayLines.length ? sayLines.length * 38 + 34 : 0;
    // The largest quote size that fits, down to a floor; past that it is cut short.
    const room = foot - 54 - PAD * 0.8 - sayHeight;
    let size = 60,
      quoteLines;
    for (; ; size -= 2) {
      ctx.font = `${size}px ${read}`;
      quoteLines = lines(ctx, `“${words}”`, width);
      if (quoteLines.length * size * 1.28 <= room || size <= 30) break;
    }
    const lead = size * 1.28;
    if (quoteLines.length * lead > room)
      quoteLines = clip(ctx, `“${words}”`, width, Math.max(1, Math.floor(room / lead)));
    const block = quoteLines.length * lead + sayHeight;
    let y = PAD * 0.8 + Math.max(0, (room + sayHeight - block) / 2) + size;

    ctx.fillStyle = PAPER;
    ctx.font = `${size}px ${read}`;
    quoteLines.forEach((line, i) => {
      // The opening quote mark hangs in the margin, so the words line up.
      const hang = i === 0 && line.startsWith("“") ? ctx.measureText("“").width : 0;
      ctx.fillText(line, PAD - hang, y);
      y += lead;
    });
    if (sayLines.length) {
      y += 34 - lead + 38;
      ctx.font = `27px ${ui}`;
      ctx.globalAlpha = 0.86;
      for (const line of sayLines) {
        ctx.fillText(line, PAD, y);
        y += 38;
      }
      ctx.globalAlpha = 1;
    }

    // The source: title in italic, then the authors.
    let x = PAD;
    const markWidth = branded ? 150 : 0;
    ctx.globalAlpha = 0.78;
    ctx.font = `italic 26px ${read}`;
    const name = clip(ctx, title || "", width - markWidth - 40, 1)[0] || "";
    ctx.fillText(name, x, foot);
    x += ctx.measureText(name).width;
    if (authors) {
      ctx.font = `24px ${ui}`;
      x += 11;
      ctx.fillText("·", x, foot);
      x += ctx.measureText("·").width + 11;
      const by = clip(ctx, authors, Math.max(0, W - PAD - markWidth - 40 - x), 1)[0];
      if (by && by !== "…") ctx.fillText(by, x, foot);
    }
    ctx.globalAlpha = 1;

    if (branded) {
      ctx.globalAlpha = 0.62;
      ctx.font = `600 21px ${ui}`;
      const label = "LeafDesk",
        lw = ctx.measureText(label).width,
        right = W - PAD;
      ctx.fillText(label, right - lw, foot);
      mark(ctx, right - lw - 30, foot - 20, 24, PAPER);
      ctx.globalAlpha = 1;
    }
    return canvas;
  }

  // The card as base64 PNG, for the app to copy or save.
  async function png(options) {
    const canvas = await draw(options);
    return canvas.toDataURL("image/png").replace(/^data:image\/png;base64,/, "");
  }

  return { draw, png, ground };
})();
