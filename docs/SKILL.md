---
name: design-system-river-the-ai-that-works-everywhere-you-do
description: Creates implementation-ready design-system guidance with tokens, component behavior, and accessibility standards. Use when creating or updating UI rules, component specifications, or design-system documentation.
---

<!-- TYPEUI_SH_MANAGED_START -->

# River: The AI that works everywhere you do

## Mission
Deliver implementation-ready design-system guidance for River: The AI that works everywhere you do that can be applied consistently across marketing site interfaces.

## Brand
- Product/brand: River: The AI that works everywhere you do
- URL: https://meetriver.com/
- Audience: readers and knowledge seekers
- Product surface: marketing site

## Style Foundations
- Visual style: structured, accessible, implementation-first
- Main font style: `font.family.primary=Inter`, `font.family.stack=Inter, Inter Fallback, -apple-system, BlinkMacSystemFont, Segoe UI, sans-serif`, `font.size.base=15px`, `font.weight.base=400`, `font.lineHeight.base=22.5px`
- Typography scale: `font.size.xs=6.55px`, `font.size.sm=6.91px`, `font.size.md=7.27px`, `font.size.lg=7.81px`, `font.size.xl=8.33px`, `font.size.2xl=8.82px`, `font.size.3xl=9.19px`, `font.size.4xl=9.31px`
- Color palette: `color.text.primary=#1d1d1f`, `color.text.secondary=#1a1a1a`, `color.text.tertiary=#1f1f1f`, `color.text.inverse=#6e6e73`, `color.surface.base=#000000`, `color.surface.muted=#ffffff`, `color.surface.raised=#f3f3f3`, `color.surface.strong=#f2f6fc`
- Spacing scale: `space.1=1.45px`, `space.2=1.96px`, `space.3=2.91px`, `space.4=2.94px`, `space.5=3.32px`, `space.6=3.68px`, `space.7=3.92px`, `space.8=4.36px`
- Radius/shadow/motion tokens: `radius.xs=3.92px`, `radius.sm=5.82px`, `radius.md=5.87px`, `radius.lg=6.63px`, `radius.xl=8px`, `radius.2xl=10.18px`, `radius.step7=11.75px`, `radius.step8=13.27px` | `shadow.1=rgba(0, 0, 0, 0.06) 0px 0.363636px 0px 0px inset`, `shadow.2=rgba(60, 64, 67, 0.3) 0px 0.91875px 2.75625px 0px, rgba(60, 64, 67, 0.15) 0px 3.675px 7.35px 2.75625px`, `shadow.3=rgb(199, 199, 204) 0px 0px 0px 0.363636px inset` | `motion.duration.instant=150ms`, `motion.duration.fast=200ms`, `motion.duration.normal=300ms`, `motion.duration.slow=900ms`

## Accessibility
- Target: WCAG 2.2 AA
- Keyboard-first interactions required.
- Focus-visible rules required.
- Contrast constraints required.

## Writing Tone
concise, confident, implementation-focused

## Rules: Do
- Use semantic tokens, not raw hex values in component guidance.
- Every component must define required states: default, hover, focus-visible, active, disabled, loading, error.
- Responsive behavior and edge-case handling should be specified for every component family.
- Accessibility acceptance criteria must be testable in implementation.

## Rules: Don't
- Do not allow low-contrast text or hidden focus indicators.
- Do not introduce one-off spacing or typography exceptions.
- Do not use ambiguous labels or non-descriptive actions.

## Guideline Authoring Workflow
1. Restate design intent in one sentence.
2. Define foundations and tokens.
3. Define component anatomy, variants, and interactions.
4. Add accessibility acceptance criteria.
5. Add anti-patterns and migration notes.
6. End with QA checklist.

## Required Output Structure
- Context and goals
- Design tokens and foundations
- Component-level rules (anatomy, variants, states, responsive behavior)
- Accessibility requirements and testable acceptance criteria
- Content and tone standards with examples
- Anti-patterns and prohibited implementations
- QA checklist

## Component Rule Expectations
- Include keyboard, pointer, and touch behavior.
- Include spacing and typography token requirements.
- Include long-content, overflow, and empty-state handling.

## Quality Gates
- Every non-negotiable rule must use "must".
- Every recommendation should use "should".
- Every accessibility rule must be testable in implementation.
- Prefer system consistency over local visual exceptions.

<!-- TYPEUI_SH_MANAGED_END -->
