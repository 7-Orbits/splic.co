# River: The AI that works everywhere you do

## Mission
Create implementation-ready, token-driven UI guidance for River: The AI that works everywhere you do that is optimized for consistency, accessibility, and fast delivery across marketing site.

## Brand
- Product/brand: River: The AI that works everywhere you do
- URL: https://meetriver.com/
- Audience: readers and knowledge seekers
- Product surface: marketing site

## Style Foundations
- Visual style: structured, tokenized, content-first
- Main font style: `font.family.primary=Inter`, `font.family.stack=Inter, Inter Fallback, -apple-system, BlinkMacSystemFont, Segoe UI, sans-serif`, `font.size.base=15px`, `font.weight.base=400`, `font.lineHeight.base=22.5px`
- Typography scale: `font.size.xs=6.55px`, `font.size.sm=6.91px`, `font.size.md=7.27px`, `font.size.lg=7.71px`, `font.size.xl=8.08px`, `font.size.2xl=8.33px`, `font.size.3xl=8.82px`, `font.size.4xl=9.31px`
- Color palette: `color.text.primary=#1d1d1f`, `color.text.secondary=#1a1a1a`, `color.text.tertiary=#1f1f1f`, `color.text.inverse=#6e6e73`, `color.surface.base=#000000`, `color.surface.muted=#ffffff`, `color.surface.raised=#f2f6fc`, `color.surface.strong=#f3f3f3`
- Spacing scale: `space.1=1.45px`, `space.2=1.96px`, `space.3=2.91px`, `space.4=2.94px`, `space.5=3.32px`, `space.6=3.68px`, `space.7=3.92px`, `space.8=4.36px`
- Radius/shadow/motion tokens: `radius.xs=3.92px`, `radius.sm=5.82px`, `radius.md=5.87px`, `radius.lg=6.63px`, `radius.xl=8px`, `radius.2xl=10.18px`, `radius.step7=11.75px`, `radius.step8=14.68px` | `shadow.1=rgba(0, 0, 0, 0.06) 0px 0.363636px 0px 0px inset`, `shadow.2=rgba(60, 64, 67, 0.3) 0px 0.734124px 2.20237px 0px, rgba(60, 64, 67, 0.15) 0px 2.9365px 5.87299px 2.20237px`, `shadow.3=rgba(60, 64, 67, 0.3) 0px 0.91875px 2.75625px 0px, rgba(60, 64, 67, 0.15) 0px 3.675px 7.35px 2.75625px`, `shadow.4=rgb(199, 199, 204) 0px 0px 0px 0.363636px inset` | `motion.duration.instant=150ms`, `motion.duration.fast=200ms`, `motion.duration.normal=300ms`, `motion.duration.slow=900ms`

## Accessibility
- Target: WCAG 2.2 AA
- Keyboard-first interactions required.
- Focus-visible rules required.
- Contrast constraints required.

## Writing Tone
Concise, confident, implementation-focused.

## Rules: Do
- Use semantic tokens, not raw hex values, in component guidance.
- Every component must define states for default, hover, focus-visible, active, disabled, loading, and error.
- Component behavior should specify responsive and edge-case handling.
- Interactive components must document keyboard, pointer, and touch behavior.
- Accessibility acceptance criteria must be testable in implementation.

## Rules: Don't
- Do not allow low-contrast text or hidden focus indicators.
- Do not introduce one-off spacing or typography exceptions.
- Do not use ambiguous labels or non-descriptive actions.
- Do not ship component guidance without explicit state rules.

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
- Include known page component density: links (41), cards (17), lists (6), tables (6), buttons (4), navigation (4).

- Extraction diagnostics: Audience and product surface inference confidence is low; verify generated brand context.

## Quality Gates
- Every non-negotiable rule must use "must".
- Every recommendation should use "should".
- Every accessibility rule must be testable in implementation.
- Teams should prefer system consistency over local visual exceptions.
