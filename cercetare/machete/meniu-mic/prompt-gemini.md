# Prompt pentru Gemini: variante vizuale de main menu

Scurt: prompt-ul de mai jos descrie ecranul exact asa cum e in aplicatie
(paleta, fonturi, texte, animatii, proportii). Se da in engleza, ca modelele
de imagini raspund mai bine, si se cere **4 variante diferite** pe aceeasi
structura. Capturile actuale, de pus langa rezultate:
`cercetare/machete/meniu-previzualizare/capturi/aplicatie-meniu-mic-1440x900.png`.

---

## Prompt (de copiat ca atare)

Design 4 distinct visual directions for the main menu / launcher screen of a
Windows desktop tool called **GMotion**. It is a T-SQL schema diff engine for
ERP databases: it compares a "Before" database state against an "After" state
and shows what changed. The audience is SQL developers and ERP implementers,
so it must read as a serious professional engineering tool, not as a consumer
app, not as a game launcher, and not as a crypto landing page.

Output: 1440 x 900 px, 16:10, flat UI mockup seen straight on (no perspective,
no device frame, no hand, no desk photo, no browser chrome). Dark theme only.

**Fixed structure — keep it in every variant:**
- Deep space / nebula background: near-black navy, two very soft wide glows,
  one amber and one teal, meeting along a faint vertical seam in the middle
  (the "fissure" between the Before and After halves). Very low contrast,
  background only, never competing with the text. Fine sparse dust grains.
- Centered, vertically stacked, a single narrow column, everything in the
  middle third of the screen; large empty space left, right and bottom.
- Top of the column: the wordmark `<gMotion/>`, written like code. The `<`
  and `/>` are thin and dim, the `g` is amber and bold, the letter `o` of
  "Motion" is replaced by a small glowing sphere (a tiny planet with a soft
  halo around it), "Motion" is a tight sans-serif in near-white.
- Under the wordmark, one line of small monospace text, letter-spaced, dim:
  `before // t-sql diff engine // after`
- Under it, a tool-panel header: the small letter-spaced monospace label
  `MODULES`, then a 1px hairline rule filling the remaining width, then `[4]`
  at the right.
- Under the header, exactly 4 list rows, 7 px apart, each row ~40 px tall,
  almost square corners (3 px), 1px border, and a 3px vertical accent gutter
  bar along the left edge of the row (like an editor gutter). Each row has,
  left to right: a small square key badge with a monospace digit (1, 2, 3, 4),
  the row title in monospace semibold ~13 px, and at the right a tiny
  rectangular outlined status tag in monospace uppercase (`NOW` for the first
  row, `SOON` for the other three).
  Rows, in order: `Object comparison` / `SQL kit on database` /
  `Initial analysis` / `Settings`.
- Row 1 is the selected row: amber border, amber gutter bar, slightly lighter
  background, and it is expanded — under its title there is a dim monospace
  line written as a SQL comment, `-- before against after`, and beneath that a
  small solid amber button, ~30 px tall, with monospace uppercase `OPEN` and a
  `return` arrow glyph. The other three rows are collapsed.
- Bottom of the column: one dim monospace hint line, letter-spaced:
  `1-4 select  -  Enter opens  -  Esc quits`
- A faint shooting star crossing the empty band above the wordmark: a long,
  flat, almost-horizontal streak, bright head and a tail that fades out. Thin
  and subtle, like a lens flake, never crossing the text.

**Exact palette (do not drift):** background rows `#0D1324`, hovered row
`#16203C`, selected row `#1B2440`, borders `#2A3658`, primary text `#EEF1FF`,
secondary text `#A3ACD0`, tertiary / dim text `#7D87AB`, accent amber
`#FBBF24`, text on amber `#1A1200`. Only one accent colour. Teal appears
exclusively in the background glow, never on a control.

**Typography:** a geometric sans (Geist / Inter family) for the wordmark only;
everything else in a monospace (Geist Mono / JetBrains Mono). Small sizes:
nothing above 14 px except the wordmark. Generous letter-spacing on uppercase
labels.

**The 4 variants should differ in the details, not in the structure.** Vary:
the treatment of the module header (hairline rule vs. a console prompt like
`gmotion>` with a blinking block cursor vs. bracketed section markers), the
look of the rows (flat panel vs. terminal lines prefixed with `>` vs. rows
that look like table records with a thin column separator), the key badges
(square outline vs. `[1]` in brackets vs. a function-key cap), the density
(tighter, 32 px rows vs. the current 40 px), the background (more nebula vs.
almost pure black with a faint blueprint/grid vs. a very subtle scanline), and
how the status tags read (`NOW` / `SOON` vs. `v1` / `wip` vs. a small dot).
Keep every variant quiet, dark, aligned on one grid, and clearly a developer
tool. No icons with rounded cartoon shapes, no gradients on buttons, no
glassmorphism, no 3D, no stock illustration, no fake data charts, no
screenshot-in-screenshot preview panel.
