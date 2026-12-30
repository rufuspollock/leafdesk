// Quote cards: a note drawn as a 1200x630 picture, in the reading page's own type.
// Kept apart from page.js, which only asks for a card and passes on the picture.
window.leafdeskCard = (() => {
  "use strict";
  // The card's size: wide (1200x630, a link's preview) or portrait (1080x1350, Instagram's).
  let W = 1200,
    H = 630;
  const
    SCALE = 2,
    PAD = 96;
  // The app's own paper and print.
  const PAPER = "#FBFBF8",
    PRINT = "#16171A",
    QUIET = "#63656B",
    INK = "#1F3FA8";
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
  function mark(ctx, x, y, size, colour, rule) {
    const w = size * 0.76,
      t = size * 0.09;
    ctx.save();
    ctx.strokeStyle = colour;
    ctx.lineWidth = t;
    ctx.beginPath();
    ctx.roundRect(x + t / 2, y + t / 2, w - t, size - t, size * 0.05);
    ctx.stroke();
    ctx.strokeStyle = rule;
    ctx.beginPath();
    ctx.moveTo(x + w * 0.67, y + t / 2);
    ctx.lineTo(x + w * 0.67, y + size - t / 2);
    ctx.stroke();
    ctx.restore();
  }

  // A cover as a book lying on the paper: a hairline edge and a soft shadow under it.
  function paint(ctx, img, x, y, w, h) {
    ctx.save();
    ctx.shadowColor = "rgba(22,23,26,0.18)";
    ctx.shadowBlur = h > 200 ? 28 : 10;
    ctx.shadowOffsetY = h > 200 ? 10 : 3;
    ctx.drawImage(img, x, y, w, h);
    ctx.restore();
    ctx.strokeStyle = "rgba(22,23,26,0.12)";
    ctx.lineWidth = 1;
    ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
  }

  // {quote, comment, title, authors, mark, cover, layout} -> a canvas at twice the card's
  // size. `cover` is a loaded image; `layout` puts it by the source ("foot"), or large to the
  // "right" or "left" of the quote.
  async function draw({
    quote,
    comment,
    title,
    authors,
    mark: branded = true,
    cover,
    layout,
    shape,
  }) {
    const tall = shape === "portrait";
    const read = family("--read", "Literata, Georgia, serif"),
      ui = family("--ui", "'Source Sans 3', sans-serif");
    await Promise.all(
      [`64px ${read}`, `italic 26px ${read}`, `28px ${ui}`, `600 22px ${ui}`].map((f) =>
        document.fonts.load(f).catch(() => {}),
      ),
    );
    [W, H] = tall ? [1080, 1350] : [1200, 630];
    const canvas = document.createElement("canvas");
    canvas.width = W * SCALE;
    canvas.height = H * SCALE;
    const ctx = canvas.getContext("2d");
    ctx.scale(SCALE, SCALE);
    ctx.fillStyle = PAPER;
    ctx.fillRect(0, 0, W, H);
    ctx.textBaseline = "alphabetic";

    const foot = H - 78,
      words = (quote || "").replace(/\s+/g, " ").trim().replace(/^["“”']+|["“”']+$/g, ""),
      said = plain(comment);
    // The book's cover, if there is one: small by the source, or large beside the quote.
    // On a portrait card the cover heads it, with the title and authors beside, like a book's
    // own record; the quote below gets the width and is set large, for a phone.
    const shown = cover && cover.naturalWidth ? (tall ? "head" : layout || "foot") : null,
      aspect = shown ? cover.naturalWidth / cover.naturalHeight : 0,
      bigH = tall ? 480 : 400,
      bigW = Math.round(bigH * aspect),
      smallH = 76,
      smallW = Math.round(smallH * aspect);
    let left = PAD,
      width = W - PAD * 2,
      bottom = foot - 54,
      top = PAD * 0.8;
    if (shown === "right") width -= bigW + 72;
    if (shown === "left") {
      left += bigW + 80;
      width -= bigW + 80;
    }
    if (shown === "foot") bottom = foot - smallH - 28;
    if (shown === "head") {
      const ch = 280,
        cw = Math.round(ch * aspect),
        tx = PAD + cw + 44,
        tw = W - PAD - tx;
      paint(ctx, cover, PAD, PAD, cw, ch);
      ctx.font = `italic 42px ${read}`;
      const names = clip(ctx, title || "", tw, 3);
      ctx.font = `30px ${ui}`;
      const bys = authors ? clip(ctx, authors, tw, 2) : [];
      let ty = PAD + ch - bys.length * 40 - (bys.length ? 18 : 0) - (names.length - 1) * 52 - 4;
      ctx.fillStyle = PRINT;
      ctx.font = `italic 42px ${read}`;
      for (const n of names) {
        ctx.fillText(n, tx, ty);
        ty += 52;
      }
      ty += bys.length ? 18 - 52 + 40 : 0;
      ctx.fillStyle = QUIET;
      ctx.font = `30px ${ui}`;
      for (const b of bys) {
        ctx.fillText(b, tx, ty);
        ty += 40;
      }
      top = PAD + ch + 56;
    }
    if (shown === "right" || shown === "left") {
      const cy = top + (bottom - top - bigH) / 2 + 6;
      paint(ctx, cover, shown === "right" ? W - PAD - bigW : PAD, cy, bigW, bigH);
    }

    // The comment first, so the quote knows how much room it has.
    // A portrait card is read small, on a phone: everything on it is larger.
    const sayFont = tall ? 32 : 27,
      sayLead = tall ? 44 : 38;
    ctx.font = `${sayFont}px ${ui}`;
    const sayLines = said ? clip(ctx, said, width, tall ? 3 : 2) : [],
      sayHeight = sayLines.length ? sayLines.length * sayLead + 34 : 0;
    // The largest quote size that fits, down to a floor; past that it is cut short.
    const room = bottom - top - sayHeight;
    // Past the floor the quote is cut short; a portrait card is seen small, on a phone.
    const floor = tall ? 54 : 30;
    let size = tall ? 76 : 60,
      quoteLines;
    for (; ; size -= 2) {
      ctx.font = `${size}px ${read}`;
      quoteLines = lines(ctx, `“${words}”`, width);
      if (quoteLines.length * size * 1.28 <= room || size <= floor) break;
    }
    const lead = size * 1.28;
    if (quoteLines.length * lead > room)
      quoteLines = clip(ctx, `“${words}”`, width, Math.max(1, Math.floor(room / lead)));
    const block = quoteLines.length * lead + sayHeight;
    let y = top + Math.max(0, (room + sayHeight - block) / 2) + size;

    ctx.fillStyle = PRINT;
    ctx.font = `${size}px ${read}`;
    quoteLines.forEach((line, i) => {
      // The opening quote mark hangs in the margin, so the words line up.
      const hang = i === 0 && line.startsWith("“") ? ctx.measureText("“").width : 0;
      ctx.fillText(line, left - hang, y);
      y += lead;
    });
    if (sayLines.length) {
      y += 34 - lead + sayLead;
      ctx.font = `${sayFont}px ${ui}`;
      ctx.fillStyle = PRINT;
      for (const line of sayLines) {
        ctx.fillText(line, left, y);
        y += sayLead;
      }
    }

    // The source: title in italic, then the authors; beside a small cover, one above the other.
    const markWidth = branded ? 150 : 0;
    ctx.fillStyle = QUIET;
    if (shown === "foot") {
      const ct = foot + 8 - smallH,
        tx = PAD + smallW + 22,
        tw = W - PAD - markWidth - 40 - tx;
      paint(ctx, cover, PAD, ct, smallW, smallH);
      ctx.font = `italic 26px ${read}`;
      ctx.fillText(clip(ctx, title || "", tw, 1)[0] || "", tx, ct + 32);
      ctx.font = `24px ${ui}`;
      if (authors) ctx.fillText(clip(ctx, authors, tw, 1)[0] || "", tx, ct + 66);
    } else if (shown !== "head") {
      let x = PAD;
      ctx.font = `italic ${tall ? 32 : 26}px ${read}`;
      const name = clip(ctx, title || "", W - PAD * 2 - markWidth - 40, 1)[0] || "";
      ctx.fillText(name, x, foot);
      x += ctx.measureText(name).width;
      if (authors) {
        ctx.font = `${tall ? 28 : 24}px ${ui}`;
        x += 11;
        ctx.fillText("·", x, foot);
        x += ctx.measureText("·").width + 11;
        const by = clip(ctx, authors, Math.max(0, W - PAD - markWidth - 40 - x), 1)[0];
        if (by && by !== "…") ctx.fillText(by, x, foot);
      }
    }

    if (branded) {
      ctx.fillStyle = QUIET;
      ctx.font = `600 ${tall ? 25 : 21}px ${ui}`;
      const label = "LeafDesk",
        lw = ctx.measureText(label).width,
        right = W - PAD;
      ctx.fillText(label, right - lw, foot);
      mark(ctx, right - lw - 30, foot - 20, 24, PRINT, INK);
    }
    return canvas;
  }

  // The card as base64 PNG, for the app to copy or save.
  async function png(options) {
    const canvas = await draw(options);
    return canvas.toDataURL("image/png").replace(/^data:image\/png;base64,/, "");
  }

  return { draw, png };
})();
