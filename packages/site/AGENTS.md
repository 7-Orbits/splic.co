# Splic.co — You bring the vision. Splic does the editing.

## Mission
Create implementation-ready, token-driven UI guidance for Splic.co — You bring the vision. Splic does the editing. that is optimized for consistency, accessibility, and fast delivery across marketing site.

## Brand
- Product/brand: Splic.co — You bring the vision. Splic does the editing.
- URL: https://splic-lemon.vercel.app/
- Audience: video editors, AI-agent tinkerers, and creators who want transparent local/cloud control
- Product surface: marketing site

## Style Foundations
Source of truth: `packages/site/app/globals.css` `@theme` (Splic Marketing Website Design System). Spec: `docs/DESIGN.md`; reference extraction: `docs/reference-river/DESIGN.md`.

- Visual style: structured, tokenized, content-first **light** system (white canvas, single gray band `#f5f5f7`, ink CTAs); the accent is ink, not a hue — color appears only in status tokens and decorative ambient light
- Main font style: Inter Variable (`--font-inter` via `next/font/google`), base 16px, weight 400, line-height 1.65; Geist Mono (`--font-geist-mono`) retained for workspace-mock chrome only
- Typography scale: `xs=11px`, `sm=12px`, `md=14px`, `base=16px`, `lg=18px`, `xl=20px`, `2xl=24px`, `3xl=30px`, `4xl=40px`, `5xl=52px`, `6xl=64px`, `hero=clamp(2.25rem,5vw,3.875rem)`; heading roles `page=clamp(2.25rem,4.6vw,3.5rem)` (lh 1.05, `-0.03em`), `section=clamp(1.75rem,3.4vw,2.75rem)` (lh 1.08, `-0.032em`); tracking lives in `.headline.text-hero|.text-page|.text-section`, never inline
- Color palette: `text.primary=#17181c`, `text.secondary=#55585e`, `text.tertiary=#6e6e73` (≥4.5:1 on `#f5f5f7`), `text.inverse=#FFFFFF`, `text.link=#17181C`; `surface.base=#FFFFFF`, `surface.primary=#FAFAFA`, `surface.raised=#F5F5F7`, `surface.elevated=#F1F2F4`, `surface.interactive=#E8E8ED`, `surface.inverse=#17181C` (ink); `accent.primary=#17181C` (hover `#000000`, active `#33353B`), `accent.secondary=#2F6B78`, `accent.success=#1F7A4D` (strong `#157A4B`), `accent.warning=#8A5A13`, `accent.error=#B42318`; `border.subtle=#E9EAEC`, `border.default=#DCDDE1`, `border.strong=#C7C8CD`, `border.focus=#17181C`, `border.interactive=#76777D` (derived, >=3:1)
- Spacing scale: Tailwind default spacing; section rhythm `padding-block: clamp(72px,9vw,120px)` via `.section-pad`, page padding 16/20/28/40px via `.container-page`, navbar height 56px (52px mobile)
- Radius tokens: `xs=4px`, `sm=6px`, `md=8px`, `lg=12px`, `xl=16px`, `2xl=20px`, `3xl=24px` (content cards), `pill=999px` (all buttons)
- Shadow tokens: `subtle`, `surface`, `product`, `focus`, `hero-preview`, `mega-menu` — all light-cast gray (`rgba(15,23,42,…)`)
- Glass tokens: white translucency + hairline ink borders (`--glass-bg rgba(255,255,255,.66)` etc.), ease `cubic-bezier(0.22, 1, 0.36, 1)`
- Ambient light: pastel blue/peach radials (`--glow-white-strong rgba(178,202,245,.55)`, `--glow-white-mid rgba(253,214,196,.45)`) used only by decorative `.ambient-light--*` layers and `.site-gradient`
- Motion: durations 100/150/220/350ms, easing `cubic-bezier(0.2, 0, 0, 1)` for UI states; reveals 0.9s expo-out (`cubic-bezier(.16,1,.3,1)`)

### Dark scope
`[data-theme="dark"]` re-declares the original dark color/shadow/glass/glow tokens for a subtree. Exactly two surfaces use it: the Console preview (console shell root) and the `WorkspaceMock` editor mock (dark app inside the light page). New dark components must render inside a `data-theme="dark"` ancestor; never hardcode dark hexes.

## Accessibility
- Target: WCAG 2.2 AA
- Keyboard-first interactions required.
- Focus-visible rules required (2px `#17181C` ink outline, 2px offset).
- Contrast constraints required (`pnpm check:contrast` gates 28 pairs).

## Writing Tone
Concise, confident, implementation-focused.

## Rules: Do
- Use semantic tokens, not raw hex values, in component guidance.
- Every component must define states for default, hover, focus-visible, active, disabled, loading, and error.
- Component behavior should specify responsive and edge-case handling.
- Interactive components must document keyboard, pointer, and touch behavior.
- Accessibility acceptance criteria must be testable in implementation.
- Interactive controls (secondary buttons, selectable tiles) must use `border-interactive`.
- Navbar follows the reference composition: logo left; Features, Plugins, Pricing, How it works, Contact; right side Console + one Download pill (compact `btn-sm` pill). Console links to the in-repo Console preview at `/console`; `NEXT_PUBLIC_CONSOLE_URL` can override it for a hosted Console. Contact routes to the real `/contact` page.
- Homepage hero is **centered** (River reference): two-line headline, centered lede (max ~640px), restrained pill CTA row, platform meta line, then the full-width product preview on the pastel glow. Page heroes on other routes may also center.

## Rules: Don't
- Do not allow low-contrast text or hidden focus indicators.
- Do not introduce one-off spacing or typography exceptions.
- Do not use ambiguous labels or non-descriptive actions.
- Do not ship component guidance without explicit state rules.
- Do not render unconfirmed pricing/entitlement drafts; show "Announced at launch".
- Do not present the Console preview as a live account surface. `/console` uses clearly labelled sample data, has no authentication or backend, and must remain `noindex`. Replace the sample data module only when a real, server-authorised account API exists.
- Do not add a second Download CTA to the navbar or left-align the homepage hero headline.

## Guideline Authoring Workflow
1. Restate design intent in one sentence.
2. Define foundations and semantic tokens.
3. Define component anatomy, variants, interactions, and state behavior.
4. Add accessibility acceptance criteria with pass/fail checks.
5. Add anti-patterns, migration notes, and edge-case handling.
6. End with a QA checklist.

## Required Output Structure
- Context and goals.
- Design tokens and foundations.
- Component-level rules (anatomy, variants, states, responsive behavior).
- Accessibility requirements and testable acceptance criteria.
- Content and tone standards with examples.
- Anti-patterns and prohibited implementations.
- QA checklist.

## Component Rule Expectations
- Include keyboard, pointer, and touch behavior.
- Include spacing and typography token requirements.
- Include long-content, overflow, and empty-state handling.
- Include known page component density: links (22), buttons (11), cards (10), navigation (1), lists (1).

## Console Preview (`/console`)

- Lives in `app/(console)/console/` with its own shell; marketing chrome lives in `app/(site)/`.
- Reuses the same tokens, Inter stack, Button, StatusBadge and glass surfaces as the marketing site.
- Sample account data is isolated in `lib/console/preview-data.ts` and always accompanied by the preview banner / `Sample` labels.
- Sidebar order: Overview, Plugins, Usage & Limits, Cloud Storage, Billing & Plans, Orders & Purchases, Security, Settings, Help & Support.
- No real auth, checkout, invoices, uploads, downloads, session revocation, profile persistence or account deletion. Unsupported controls must be disabled with an honest reason, never fake success.
- Keep `/console` out of `sitemap.ts` and disallowed in `robots.ts`.

## Quality Gates
- Every non-negotiable rule must use "must".
- Every recommendation should use "should".
- Every accessibility rule must be testable in implementation.
- Teams should prefer system consistency over local visual exceptions.
