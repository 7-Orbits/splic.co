# Splic Marketing Site — Design Specification (Light, River-informed)

Implementation-ready design system for the Splic marketing website
(`packages/site`). This document is the adapted specification: River's
composition and craft (extracted in `docs/reference-river/DESIGN.md`) applied
to Splic's identity, content and constraints. Nothing here copies River's
branding, logo, copy or assets.

## Context and goals

- **Product/brand:** Splic.co — "You bring the vision. Splic does the editing."
- **Surface:** marketing site (Next.js App Router, Tailwind CSS 4, CSS-first `@theme`)
- **Reference:** https://meetriver.com/ — white canvas, ink CTAs, gray bands,
  oversized tightly-tracked headings, device-frame product previews, quiet motion.
- **Intent:** the same visual quality and composition as the reference, rendered
  in Splic's achromatic identity (accent = ink, never a hue) on a white/light canvas.
- **Source of truth:** `packages/site/app/globals.css` (`@theme` tokens + component
  classes). This file documents them; the CSS implements them.

## 1. Design tokens and foundations

All colors are semantic tokens in `@theme`. Token **names are stable** — the
contrast gate (`pnpm check:contrast`) asserts 28 pairs against them; values may
be tuned, names must not change. One deliberate exception: the dark palette is
re-declared under `[data-theme="dark"]` (see §7).

### 1.1 Surfaces

| Token | Value | Role |
|---|---|---|
| `surface-base` | `#ffffff` | Page canvas |
| `surface-primary` | `#fafafa` | Tinted rows, mock chrome on light |
| `surface-raised` | `#f5f5f7` | Section bands, secondary button fill |
| `surface-elevated` | `#f1f2f4` | Nested cards, hover fills, toast surface |
| `surface-interactive` | `#e8e8ed` | Disabled fills, strong hover (secondary btn) |
| `surface-inverse` | `#17181c` | Ink: primary buttons, skip link, selection |

### 1.2 Text

| Token | Value | Contrast (min pair) |
|---|---|---|
| `text-primary` | `#17181c` | 15.8:1 on elevated |
| `text-secondary` | `#55585e` | 5.8:1 on interactive |
| `text-tertiary` | `#6e6e73` | 4.7:1 on raised |
| `text-inverse` | `#ffffff` | 17.7:1 on inverse surface |
| `text-link` | `#17181c` | 15.8:1 (links are ink; underline carries affordance) |

Hierarchy rule: one heading/lede/body step per block — primary for headings and
emphasis, secondary for ledes and support copy, tertiary for meta/eyebrow/captions.

### 1.3 Accent (achromatic identity)

| Token | Value | Role |
|---|---|---|
| `accent-primary` | `#17181c` | Active nav underline, selected states, caret, playhead |
| `accent-primary-hover` | `#000000` | Primary button hover |
| `accent-primary-active` | `#33353b` | Primary button pressed |
| `accent-secondary` | `#2f6b78` | Info status |
| `accent-success` / `-strong` | `#1f7a4d` / `#157a4b` | Success status / waitlist confirmation |
| `accent-warning` | `#8a5a13` | Warning status |
| `accent-error` | `#b42318` | Error status |

Splic's accent is **not a color**. Hue appears only in status semantics and in
decorative ambient light. River's blue is never used as a brand color; focus
rings are ink.

### 1.4 Borders

| Token | Value | Role |
|---|---|---|
| `border-subtle` | `#e9eaec` | Hairlines, dividers, card edges (decorative) |
| `border-default` | `#dcdde1` | Control edges, secondary button border |
| `border-strong` | `#c7c8cd` | Hovered control edges |
| `border-focus` | `#17181c` | Global focus ring (≥3:1 everywhere) |
| `border-interactive` | `#76777d` | Selectable tiles/controls needing 1.4.11 (4.5:1) |

### 1.5 Typography

Font: **Inter** (`--font-inter`) for everything; **Geist Mono**
(`--font-geist-mono`) only inside workspace-mock chrome.

| Role | Spec |
|---|---|
| `text-hero` (H1) | `clamp(2.25rem, 5vw, 3.875rem)` / 600 / 1.04 / `-0.036em` |
| `text-page` (page H1) | `clamp(2.25rem, 4.6vw, 3.5rem)` / 600 / 1.05 / `-0.03em` |
| `text-section` (H2) | `clamp(1.75rem, 3.4vw, 2.75rem)` / 600 / 1.08 / `-0.032em` |
| `.lede` | `clamp(1.0625rem, 1.35vw, 1.1875rem)` / 400 / 1.5 / `-0.012em` / `text-secondary` |
| `.eyebrow` | 11px / 600 / uppercase / `.08em` / `text-tertiary` |
| Scale | `xs 11 · sm 12 · md 14 · base 16 · lg 18 · xl 20 · 2xl 24 · 3xl 30 · 4xl 40 · 5xl 52 · 6xl 64px` |
| Nav link | 14px / 500 / `-0.005em` / `text-secondary` → hover `text-primary` |
| Buttons | md 14/500 · lg 16/600 `-0.01em` (River: hero 17/600, in-card 15) |

Tracking lives in `.headline.text-hero|.text-page|.text-section` — never as
inline `letterSpacing` styles. Headings must use `text-wrap: balance` (via
`.headline`).

### 1.6 Spacing, radius, containers

- Section rhythm: `.section-pad` → `padding-block: clamp(72px, 9vw, 120px)`.
- Containers: `.container-page` (1200px, 16/20/28/40px side padding),
  `.container-hero` (1280px), header 1248px (Phase 4), hero copy ≤1028px.
- Radius: `xs 4 · sm 6 · md 8 · lg 12 · xl 16 · 2xl 20 · 3xl 24 (content cards) · pill 999`.
- Buttons are pills at every size; cards are 22–24px (`radius-3xl` for content cards).

### 1.7 Elevation and atmosphere

| Token | Value |
|---|---|
| `shadow-subtle` | `0 1px 2px rgba(15,23,42,.05)` |
| `shadow-surface` | `0 4px 16px rgba(15,23,42,.08)` |
| `shadow-product` | hairline + `0 18px 40px -12px rgba(15,23,42,.18)`, `0 40px 80px -30px rgba(15,23,42,.16)` |
| `shadow-hero-preview` | hairline ring + layered gray depth (River window stack, tuned) |
| `shadow-mega-menu` | hairline + `0 12px 32px rgba(15,23,42,.14)` (River measured) |

Ambient light (`--glow-*`): River's measured pastels — blue
`rgba(178,202,245,.55)`, peach `rgba(253,214,196,.45)`, soft blue
`rgba(203,214,246,.3)` — used only by `.ambient-light--*` decorative layers
and the `.site-gradient` page haze. Never behind body copy at full strength.

### 1.8 Glass system (light)

`--glass-bg rgba(255,255,255,.66)` · border `rgba(15,23,42,.08)` · hover border
`rgba(15,23,42,.16)` · shadow `0 8px 32px rgba(15,23,42,.08)` · highlight
`inset 0 1px 0 rgba(255,255,255,.75)` · ease `cubic-bezier(.22,1,.36,1)` / 220ms.

Component classes: `.glass` (cards), `.glass-frame` (solid white window pane
for previews), `.glass-nav` (white `.82` + blur 12, hairline on scroll),
`.glass-modal` (`.94` sheet), `.glass-mega-menu` (`.97` panel), `.glass-pill`,
`.glass-chip` (white label over screenshots), `.glass-footer` (`#fafafa` band
with top hairline), `.glass-field` (white inputs, ink focus), `.glass-selected`
/ `.glass-accent-top` (ink edges).

## 2. Component-level rules

### 2.1 Header (`site-header.tsx`)

- Sticky full-width bar, 56px row (52px ≤767px), 1248px container.
- Rest: `rgba(255,255,255,.82)` + `blur(12px) saturate(180%)`, no border.
- Scrolled (`[data-scrolled="true"]`): `.96` white + `1px rgba(15,23,42,.1)`
  hairline + `0 1px 2px` shadow; 300ms transition.
- Order: wordmark left · nav links (Features, Plugins, Pricing, How it works,
  Contact) · right: Console (text link) + one Download pill (`btn-sm`, ink).
- Nav link states: `text-secondary` → hover `text-primary` → active 2px ink
  underline (`.nav-link[data-active]`) → focus 2px ink ring, 2px offset.
- Mega-menu: white `.97` panel, hairline, `shadow-mega-menu`, open/close
  `.12–.2s ease-out`, keyboard-operable (Enter/Space/Arrow/Esc, blur-out).
- Mobile ≤767px: hamburger → white `.94` full-screen dialog, focus trap,
  Escape closes, Lenis scroll stopped while open.
- Must not: add a second Download CTA, remove the Console link, or drop
  `aria-current` active state.

### 2.2 Buttons (`.btn*` + `components/ui/button.tsx`)

| Variant | Default | Hover | Active | Notes |
|---|---|---|---|---|
| `primary` | ink fill, white label, ink border | `#000`, `-2px`, soft cast | `#33353b`, `translate 0` | All hero/CTA emphasis |
| `secondary` / `hero-secondary` | `surface-raised` fill, `border-default` | `surface-interactive`, `border-strong`, `-2px` | flat | River's gray pill |
| `ghost` | transparent | `color-mix(currentColor 7%)` tint | flat | Low-emphasis actions |
| `auth` | white, ink hairline | `#f1f2f4`, `-2px` | `#e8e8ed` | Auth/early-access |

- Geometry: pill radius everywhere; `btn-sm` 32px, `md` 40px, `btn-nav` 36px,
  `btn-lg` 48px/24px/16px-600.
- Disabled (`:disabled`/`[aria-disabled]`): `surface-interactive` fill +
  `text-secondary` label — visible and legible, never opacity-faded.
- Focus-visible: 2px `border-focus` (ink) ring, 2px offset, both states.
- Keyboard/pointer/touch: real `<a>` when `href`, real `<button>` otherwise;
  magnetic hover (`data-magnetic`) is desktop-only enhancement, no-op on touch
  and under `prefers-reduced-motion`.

### 2.3 Cards and frames

- Content card: white on `#f5f5f7` band, `radius-3xl` (24px), hairline
  `border-subtle`, `shadow-subtle` at rest; optional hover lift `-3px` +
  `shadow-surface` on interactive cards only (`.glass-interactive`).
- Preview window (`.glass-frame`): solid white pane, hairline, window shadow —
  the dark editor mock (`WorkspaceMock`) renders **inside** it with
  `data-theme="dark"` (see §7). Never place light text on the white pane.
- Screenshot chip label: white `.92` pill, `text-secondary`.
- StateBlock: `.glass` card, centered, 32/48px padding; error gets `role="alert"`.
- StatusBadge: pill, hairline border in the status hue at 40% alpha, label text
  always present (color never the only signal).

### 2.4 Footer

- Light band: `rgba(250,250,251,.92)` + blur, `1px #e9eaec` top border,
  `0 -4px 32px rgba(15,23,42,.05)`.
- Wordmark ink; column heads 12–13px/600 `text-secondary`; links 13–15px
  `text-secondary` → hover `text-primary`; legal row above a hairline.
- Same columns/legal content as before the redesign (no content changes).

### 2.5 Section composition (page pattern)

1. Alternating bands: white page → gray `surface-raised` band → white … — one
   band color only, never two gray tones adjacent.
2. Centered section intro: `.eyebrow` + `text-section` headline + `.lede`
   (max 640px, centered) — or left-aligned intro for dense sections.
3. Grids: 2-col content cards (gap 20px), 3–4-col pricing/feature grids
   (gap 16–24px), 1-col ≤768px.
4. Every section root: `relative isolate overflow-clip` when it hosts an
   `.ambient-light` layer.

### 2.6 Forms (contact, waitlist, auth)

- `.glass-field`: white `.8` fill, hairline border, 8px radius, 12×16 padding.
- Focus: border `rgba(15,23,42,.4)` + `0 0 0 3px rgba(23,24,28,.12)` ring, plus
  the global ink outline — must remain visible on white.
- Placeholder: `text-tertiary` (4.5:1+ on white).
- Error: `accent-error` text + `role="alert"` / `aria-invalid`; success:
  `accent-success` (4.5:1 on white for the waitlist confirmation).

## 3. Responsive rules

| Breakpoint | Behavior |
|---|---|
| ≤639px | 1-col everywhere; hero CTAs stack full-width (44px+ targets); header → hamburger; side padding ≥16px |
| 640–767px | Same as above with 20–28px gutters |
| 768–1023px | 2-col grids where defined; nav visible from 768px (`--breakpoint-nav`); mega-menu clamped to viewport |
| ≥1024px | Full compositions: 3–4-col grids, sticky showcase/how-it-works stages |
| ≥1280px | Hero preview expansion, callout overlays (`xl:`) |

- Section rhythm floors at 72px; heading clamps keep ≥36px on small screens.
- `overflow-x: clip` on body + `overflow-clip` on glow hosts — no horizontal
  scroll at any width, verified at 390px.
- Touch targets ≥44px on mobile for all buttons and nav triggers.

## 4. Animation specification

| Motion | Spec |
|---|---|
| Reveal | opacity 0→1 + `translateY(24px)`→0, **0.9s** `expo-out` family (`cubic-bezier(.16,1,.3,1)`), groups stagger children (32px start) |
| Hero entrance | lines clip-reveal, then lede/actions/meta fade-rise; stagger ≈ 0/.12/.2/.32s; preview last (.35s) |
| Header scroll | background/border 300ms `cubic-bezier(.22,1,.36,1)` |
| Buttons | background 200ms, lift `translate 200ms`, active press |
| Accordion | `grid-template-rows 0fr→1fr` 220ms |
| Mega-menu / drawer | opacity + 6px rise, .12–.2s ease-out |
| Ambient drift | glow parallax only under `(hover:hover) and (pointer:fine)` |

Constraints: everything gated by `prefers-reduced-motion` (global 0.01ms
override), 2.5s no-JS failsafe removing `.js`, and `<noscript>` visibility
reset — all three must keep content visible without JS.

## 5. Accessibility requirements (testable)

- [ ] Contrast: `pnpm check:contrast` → 28/28 pairs pass (AA).
- [ ] Focus: every interactive element shows a 2px ink outline at 2px offset
      on white and on gray bands (screenshot check at 1440 and 390).
- [ ] One `h1` per page; heading levels never skip; `.headline` on all headings.
- [ ] Nav: `aria-current` on active link; mega-menu and mobile dialog fully
      keyboard operable (Tab/Shift+Tab trap, Escape, Arrow keys in the panel).
- [ ] Accordion: `aria-expanded` + `aria-controls` + `role="region"`; Enter/Space toggle.
- [ ] Platform selector: `radiogroup` with arrow-key navigation.
- [ ] Status: `StatusBadge` text always names the state; color is redundant.
- [ ] Decorative glows/spotlights are `aria-hidden` and `pointer-events: none`.
- [ ] Reduced motion: no reveals, no parallax, instant state changes.
- [ ] All form fields have programmatic labels; errors via `aria-invalid` + alert.

## 6. Content and tone

- Voice: concise, confident, implementation-focused. Splic's real messaging
  only — "You bring the vision. Splic does the editing."
- Do not invent product capabilities, pricing, or integrations; unconfirmed
  entitlements render "Announced at launch".
- No River branding, logo, copy, or assets anywhere in the site.

## 7. Dark scope (`[data-theme="dark"]`)

Two surfaces intentionally keep the **original dark palette** by re-declaring
the tokens on their subtree (utilities resolve through `var(--color-*)`, so the
scope restyles the whole subtree):

1. **Console preview** — `data-theme="dark"` on the console shell root.
   Console keeps its current dark design, `noindex`, sample-data labelling.
2. **Editor mock** — `data-theme="dark"` on the `WorkspaceMock` root. The dark
   Splic editor sits inside the light page as the product's real identity
   (mirroring the reference's dark app on white).

Rules: the scope re-declares color, shadow, glass and glow tokens only; type
scale and radii are shared. Any new component intended to be dark must render
inside a `data-theme="dark"` ancestor — never hardcode dark hexes.

## 8. Anti-patterns (prohibited)

- Raw hex in components (except third-party brand marks: Google/Microsoft logos,
  mock thumbnail gradients inside `WorkspaceMock`).
- Inline `letterSpacing` / one-off type sizes — use heading roles.
- Second gray tone adjacent to `surface-raised`; dark sections on marketing routes.
- Hue used for emphasis (buttons, links, active states) — ink only.
- Hiding focus rings, opacity-faded disabled states, hover-only information.
- Centered hero *headline rules* removed: the homepage hero **is** centered
  (per reference composition); other pages may center page heroes.
- Duplicating utilities to fake a dark component — use `data-theme="dark"`.

## 9. Visual QA checklist (per route, 1440×900 + 390×844)

- [ ] White canvas + at most one gray band tone; no dark surfaces except the
      editor mock and `/console`.
- [ ] Headings: 600 weight, negative tracking, balanced wrap, clamp sizes.
- [ ] Lede gray ≥4.5:1 on both white and `#f5f5f7`.
- [ ] Every button a pill; primary ink, secondary gray; hover/active verified.
- [ ] Focus ring visible on white at 2px/2px.
- [ ] Cards 22–24px radius, hairline, white-on-band contrast reads correctly.
- [ ] Header 56px sticky, hairline appears on scroll, no layout shift.
- [ ] Product preview on pastel glow with layered shadow; mock stays dark.
- [ ] Section rhythm 72–120px; containers ≤1280px; no orphan headings.
- [ ] Reveals fade+rise; reduced-motion and no-JS both fully visible.
- [ ] Footer light, hairline top, 13–15px links, legal row intact.
- [ ] Mobile: hamburger, stacked grids, 44px targets, zero horizontal scroll.
- [ ] Functionality: menu keyboard, dialog focus trap, FAQ, platform selector,
      pricing table scroll, console dark+noindex, auth/early-access light.

## 10. QA checklist (process)

1. `pnpm typecheck`, `pnpm lint`, `pnpm check:contrast`, `pnpm build` from `packages/site`.
2. Screenshot every route at 1440×900 and 390×844; review each shot.
3. Functional pass (keyboard + pointer) on nav, forms, accordions, selectors.
4. Re-shoot after fixes; log remaining issues in the delivery report.
