---
version: alpha
name: Portfolio-Design-System
description: A hybrid design system combining Voltagent's dark-canvas electric-green color palette and button variants with Claude's editorial typography, layout rhythm, spacing, shapes, elevation, and component structure.

colors:
  primary: "#00d992"
  primary-soft: "#2fd6a1"
  primary-deep: "#10b981"
  on-primary: "#101010"
  ink: "#f2f2f2"
  ink-strong: "#ffffff"
  body: "#bdbdbd"
  mute: "#8b949e"
  hairline: "#3d3a39"
  hairline-soft: "#b8b3b0"
  canvas: "#101010"
  canvas-soft: "#1a1a1a"
  canvas-text-soft: "#f5f6f7"

typography:
  display-xl:
    fontFamily: "Copernicus, Tiempos Headline, serif"
    fontSize: 64px
    fontWeight: 400
    lineHeight: 1.05
    letterSpacing: -1.5px
  display-lg:
    fontFamily: "Copernicus, Tiempos Headline, serif"
    fontSize: 48px
    fontWeight: 400
    lineHeight: 1.1
    letterSpacing: -1px
  display-md:
    fontFamily: "Copernicus, Tiempos Headline, serif"
    fontSize: 36px
    fontWeight: 400
    lineHeight: 1.15
    letterSpacing: -0.5px
  display-sm:
    fontFamily: "Copernicus, Tiempos Headline, serif"
    fontSize: 28px
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: -0.3px
  title-lg:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 22px
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: 0
  title-md:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 18px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: 0
  title-sm:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 16px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: 0
  body-md:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 16px
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: 0
  body-sm:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: 0
  caption:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: 0
  caption-uppercase:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: 1.5px
  code:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.6
    letterSpacing: 0
  button:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 1
    letterSpacing: 0
  nav-link:
    fontFamily: "StyreneB, Inter, sans-serif"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: 0

rounded:
  xs: 4px
  sm: 6px
  md: 8px
  lg: 12px
  xl: 16px
  pill: 9999px
  full: 9999px

spacing:
  xxs: 4px
  xs: 8px
  sm: 12px
  md: 16px
  lg: 24px
  xl: 32px
  xxl: 48px
  section: 96px

components:
  # ─── Button Variants (from Voltagent) ───
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    padding: 12px 16px
  button-outline-on-dark:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    padding: 12px 16px
  button-ghost-green:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.primary-soft}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    padding: 12px 16px
  button-pill-tag:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.pill}"
    padding: 4px 12px

  # ─── Rest of Components (from Claude, mapped to Voltagent palette) ───
  text-link:
    backgroundColor: transparent
    textColor: "{colors.primary-deep}"
    typography: "{typography.body-md}"
  top-nav:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.nav-link}"
    height: 64px
  hero-band:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.display-xl}"
    padding: 96px
  hero-illustration-card:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    rounded: "{rounded.xl}"
  feature-card:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.title-md}"
    rounded: "{rounded.lg}"
    padding: 32px
  product-mockup-card-dark:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.title-md}"
    rounded: "{rounded.lg}"
    padding: 32px
  code-window-card:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.canvas-text-soft}"
    borderColor: "{colors.hairline}"
    typography: "{typography.code}"
    rounded: "{rounded.lg}"
    padding: 24px
  model-comparison-card:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.title-md}"
    rounded: "{rounded.lg}"
    padding: 32px
  pricing-tier-card:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.title-lg}"
    rounded: "{rounded.lg}"
    padding: 32px
  pricing-tier-card-featured:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink-strong}"
    borderColor: "{colors.primary}"
    typography: "{typography.title-lg}"
    rounded: "{rounded.lg}"
    padding: 32px
  callout-card-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.title-md}"
    rounded: "{rounded.lg}"
    padding: 32px
  connector-tile:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.title-sm}"
    rounded: "{rounded.lg}"
    padding: 20px
  text-input:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.body-md}"
    rounded: "{rounded.md}"
    padding: 10px 14px
    height: 40px
  text-input-focused:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.primary}"
    rounded: "{rounded.md}"
  cookie-consent-card:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 24px
  category-tab:
    backgroundColor: transparent
    textColor: "{colors.mute}"
    typography: "{typography.nav-link}"
    padding: 8px 14px
    rounded: "{rounded.md}"
  category-tab-active:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    typography: "{typography.nav-link}"
    rounded: "{rounded.md}"
  badge-pill:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    typography: "{typography.caption}"
    rounded: "{rounded.pill}"
    padding: 4px 12px
  badge-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.caption-uppercase}"
    rounded: "{rounded.pill}"
    padding: 4px 12px
  cta-band-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.display-sm}"
    rounded: "{rounded.lg}"
    padding: 64px
  cta-band-dark:
    backgroundColor: "{colors.canvas-soft}"
    textColor: "{colors.ink}"
    borderColor: "{colors.hairline}"
    typography: "{typography.display-sm}"
    rounded: "{rounded.lg}"
    padding: 64px
  footer:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.mute}"
    borderColor: "{colors.hairline}"
    typography: "{typography.body-sm}"
    padding: 64px
---

## Overview

This design system combines **Voltagent's dark-canvas electric-green color palette and button variants** with **Claude's editorial typography, generous layout rhythm, shapes, elevation, and component architecture**.

The base atmosphere is a near-black canvas (`{colors.canvas}` — `#101010`) paired with a single electric-green brand accent (`{colors.primary}` — `#00d992`) for primary CTAs and key highlights. Headlines run a **slab-serif display** ("Copernicus" / Tiempos Headline) at weight `400` with negative letter-spacing, paired with **StyreneB / Inter** body sans and **JetBrains Mono** for code blocks.

**Key Characteristics:**
- Near-black canvas (`{colors.canvas}` — `#101010`) with off-white ink (`{colors.ink}` — `#f2f2f2`) and elevated dark cards (`{colors.canvas-soft}` — `#1a1a1a`).
- Single electric-green accent (`{colors.primary}` — `#00d992`) reserved for primary CTAs, active indicators, and high-impact callouts.
- Slab-serif display headlines (`Copernicus, Tiempos Headline, serif`) at weight `400` with negative letter-spacing, paired with humanist sans body (`StyreneB, Inter, sans-serif`).
- Tight `6px` (`{rounded.sm}`) button radius from Voltagent; hierarchical `8px`/`12px`/`16px` radii for inputs, cards, and hero containers from Claude.
- Generous section rhythm (`{spacing.section}` — `96px`) and internal card padding (`{spacing.xl}` — `32px`).

## Colors

### Brand & Accent
- **Electric Green** (`{colors.primary}` — `#00d992`): The single brand accent. Every primary CTA, every status pill, every "live" indicator, and active highlights.
- **Primary Soft** (`{colors.primary-soft}` — `#2fd6a1`): A slightly more muted green used inside `button-ghost-green` variants and tooltip / focus indicators.
- **Primary Deep** (`{colors.primary-deep}` — `#10b981`): The darker green used for inline link colour in body copy.

### Surface
- **Canvas** (`{colors.canvas}` — `#101010`): The default near-black page background.
- **Canvas Soft** (`{colors.canvas-soft}` — `#1a1a1a`): A slightly lighter dark fill used inside cards, code blocks, and form inputs to mark them visually distinct against the canvas.
- **Hairline** (`{colors.hairline}` — `#3d3a39`): `1px` solid borders — feature cards, buttons, dividers between rows. The universal "edge" colour.
- **Hairline Soft** (`{colors.hairline-soft}` — `#b8b3b0`): A lighter divider tint used in rare on-light secondary contexts.

### Text
- **Ink** (`{colors.ink}` — `#f2f2f2`): Default text colour on the dark canvas — slightly off-white to reduce contrast strain.
- **Ink Strong** (`{colors.ink-strong}` — `#ffffff`): Pure-white text for hero headlines and high-emphasis copy.
- **Body** (`{colors.body}` — `#bdbdbd`): Secondary text — supporting copy, body paragraphs in long-form sections.
- **Mute** (`{colors.mute}` — `#8b949e`): Lowest-priority on-dark text — captions, fine print, footer secondary lines.
- **On Primary** (`{colors.on-primary}` — `#101010`): Near-black text on `{colors.primary}` electric-green buttons and callouts.
- **Canvas Text Soft** (`{colors.canvas-text-soft}` — `#f5f6f7`): Used inside code mockups to keep code colour slightly cooler than surrounding body text.

### Semantic
Validation cues on the surface use `{colors.primary}` (`#00d992`) for success/active states and `{colors.mute}` / `{colors.body}` for neutral/missing states.

## Typography

### Font Family
The system runs **Copernicus** (or **Tiempos Headline** as substitute) as the slab-serif display face for headlines, and **StyreneB** (or **Inter** as substitute) as the humanist sans for body, navigation, and UI labels. **JetBrains Mono** handles code blocks. The fallback stack walks `Tiempos Headline, Garamond, "Times New Roman", serif` for display and `Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif` for body.

- Copernicus serif (weight `400`, negative tracking) → `h1`, `h2`, `h3`, hero display
- StyreneB sans (weight `400`–`500`) → body, navigation, buttons, captions, labels
- JetBrains Mono → all code blocks and terminal text

### Hierarchy

| Token | Size | Weight | Line Height | Letter Spacing | Use |
|---|---|---|---|---|---|
| `{typography.display-xl}` | 64px | 400 | 1.05 | -1.5px | Homepage h1 — Copernicus serif |
| `{typography.display-lg}` | 48px | 400 | 1.1 | -1px | Section heads — Copernicus |
| `{typography.display-md}` | 36px | 400 | 1.15 | -0.5px | Sub-section heads — Copernicus |
| `{typography.display-sm}` | 28px | 400 | 1.2 | -0.3px | Pricing tier names, callout headlines — Copernicus |
| `{typography.title-lg}` | 22px | 500 | 1.3 | 0 | Pricing plan size labels — StyreneB |
| `{typography.title-md}` | 18px | 500 | 1.4 | 0 | Feature card titles, intro paragraphs |
| `{typography.title-sm}` | 16px | 500 | 1.4 | 0 | Connector tile titles, list labels |
| `{typography.body-md}` | 16px | 400 | 1.55 | 0 | Default running-text — StyreneB |
| `{typography.body-sm}` | 14px | 400 | 1.55 | 0 | Footer body, fine-print |
| `{typography.caption}` | 13px | 500 | 1.4 | 0 | Badge labels, captions |
| `{typography.caption-uppercase}` | 12px | 500 | 1.4 | 1.5px | Category tags, "NEW" badges |
| `{typography.code}` | 14px | 400 | 1.6 | 0 | Code blocks — JetBrains Mono |
| `{typography.button}` | 14px | 500 | 1.0 | 0 | Standard button labels |
| `{typography.nav-link}` | 14px | 500 | 1.4 | 0 | Top-nav menu items |

### Principles
Display sizes use weight `400` (regular), never bold. Negative letter-spacing (`-0.3` to `-1.5px`) is essential. Body type stays at weight `400` for paragraphs, weight `500` for labels and emphasized phrases.

### Note on Font Substitutes
If Copernicus / Tiempos Headline is unavailable, **Cormorant Garamond** at weight `500` with `-0.02em` letter-spacing is the closest open-source approximation. **EB Garamond** is a fallback. For StyreneB, **Inter** is the closest match. **Söhne** is another close alternative if licensed.

## Layout

### Spacing System
- **Base unit:** `4px`.
- **Tokens:** `{spacing.xxs}` 4px · `{spacing.xs}` 8px · `{spacing.sm}` 12px · `{spacing.md}` 16px · `{spacing.lg}` 24px · `{spacing.xl}` 32px · `{spacing.xxl}` 48px · `{spacing.section}` 96px.
- **Section padding:** `{spacing.section}` (`96px`).
- **Card internal padding:** `{spacing.xl}` (`32px`) for feature cards, pricing tier cards, model comparison cards; `{spacing.lg}` (`24px`) for code-window cards and connector tiles.
- **Callout / CTA bands:** `{spacing.xxl}` (`48px`) inside callout cards; `64px` inside larger CTA bands.

### Grid & Container
- **Max content width:** `~1200px` centered.
- **Editorial body:** Single 12-column grid; hero often uses 6/6 split (`h1` left, illustration/mockup right).
- **Feature card grids:** 3-up at desktop, 2-up at tablet, 1-up at mobile.
- **Connector tile grids:** 4-up or 6-up at desktop, 2-up at tablet, 1-up at mobile.
- **Pricing grid:** 3-up at desktop, 1-up at mobile.

### Whitespace Philosophy
Generous internal padding (`32px`) and uniform section spacing (`96px`) create an editorial pacing that lets typography and code mockups breathe.

## Elevation & Depth

| Level | Treatment | Use |
|---|---|---|
| Flat | No shadow, no border | Body sections, top nav, hero bands |
| Soft hairline | `1px` `{colors.hairline}` border | Inputs, sub-nav, cards |
| Elevated surface | `{colors.canvas-soft}` background + hairline | Feature cards, code editor mockups, showcase cards |
| Featured highlight | `1px`–`2px` `{colors.primary}` border | Featured tiers, focused inputs |

Depth comes from surface stepping (`{colors.canvas}` vs `{colors.canvas-soft}`) and crisp `1px` `{colors.hairline}` borders rather than heavy drop shadows.

## Shapes

### Border Radius Scale

| Token | Value | Use |
|---|---|---|
| `{rounded.xs}` | 4px | Reserved for badge accents and tiny dropdowns |
| `{rounded.sm}` | 6px | Buttons (Voltagent button spec) and small dropdown items |
| `{rounded.md}` | 8px | Text inputs, category tabs |
| `{rounded.lg}` | 12px | Content cards (feature, pricing, code-window, comparison) |
| `{rounded.xl}` | 16px | Hero illustration container, marquee components |
| `{rounded.pill}` | 9999px | Badge pills, status tags, `button-pill-tag` |
| `{rounded.full}` | 9999px / 50% | Avatar substitutes, circular icon containers |

## Components

### Top Navigation
**`top-nav`** — Top nav bar pinned to the top of every page. `64px` tall, `{colors.canvas}` background, `{colors.ink}` text, `{typography.nav-link}`.

### Buttons (from Voltagent)

**`button-primary`** — The electric-green CTA.
- Background `{colors.primary}` (`#00d992`), text `{colors.on-primary}` (`#101010`), label `{typography.button}`, padding `12px 16px`, shape `{rounded.sm}` (`6px`).

**`button-outline-on-dark`** — The hairline-on-dark secondary button.
- Background `{colors.canvas}` (`#101010`), text `{colors.ink}` (`#f2f2f2`), `1px solid {colors.hairline}` border, padding `12px 16px`, shape `{rounded.sm}` (`6px`).

**`button-ghost-green`** — Text-only with green label, for tertiary actions.
- Background `{colors.canvas}` (`#101010`), text `{colors.primary-soft}` (`#2fd6a1`), no border, padding `12px 16px`, shape `{rounded.sm}` (`6px`).

**`button-pill-tag`** — The inline pill for category tags / status labels.
- Background `{colors.canvas}` (`#101010`), text `{colors.ink}` (`#f2f2f2`), `1px solid {colors.hairline}` border, body in `{typography.body-sm}`, padding `4px 12px`, shape `{rounded.pill}` (`9999px`).

**`text-link`** — Inline body links in `{colors.primary-deep}` (`#10b981`).

### Cards & Containers

**`hero-band`** — Dark-canvas hero with a 6-6 grid: `h1` + sub-headline + button row on the left, hero illustration card or product mockup card on the right. Vertical padding `{spacing.section}` (`96px`).

**`hero-illustration-card`** — Container holding the hero's right-side artifact (illustration or code editor mockup). Background `{colors.canvas-soft}`, rounded `{rounded.xl}` (`16px`).

**`feature-card`** — Used in 3-up feature grids. Background `{colors.canvas-soft}`, `1px solid {colors.hairline}` border, rounded `{rounded.lg}` (`12px`), internal padding `{spacing.xl}` (`32px`).

**`product-mockup-card-dark`** — Showcase card for product chrome. Background `{colors.canvas-soft}`, `1px solid {colors.hairline}`, rounded `{rounded.lg}`, internal padding `{spacing.xl}` (`32px`).

**`code-window-card`** — Code editor card with line numbers and syntax-highlighted code in `{typography.code}` (JetBrains Mono). Background `{colors.canvas-soft}`, text `{colors.canvas-text-soft}`, `1px solid {colors.hairline}`, rounded `{rounded.lg}`, padding `{spacing.lg}` (`24px`).

**`model-comparison-card`** — Comparison card on `{colors.canvas}` with `{colors.hairline}` border, rounded `{rounded.lg}`, internal padding `{spacing.xl}` (`32px`).

**`pricing-tier-card`** — Standard tier card on `{colors.canvas}` with `{colors.hairline}` border, rounded `{rounded.lg}`, padding `{spacing.xl}` (`32px`).

**`pricing-tier-card-featured`** — Featured tier card on `{colors.canvas-soft}` with `{colors.primary}` border and `{colors.ink-strong}` text.

**`callout-card-primary`** — Full-bleed accent card carrying a major call-to-action. Background `{colors.primary}` (`#00d992`), text `{colors.on-primary}` (`#101010`), rounded `{rounded.lg}`, padding `{spacing.xxl}` (`48px`).

**`connector-tile`** — Integration/stack tile on `{colors.canvas}` with `{colors.hairline}` border, rounded `{rounded.lg}`, padding `20px`.

### Inputs & Forms

**`text-input`** — Standard text input. Background `{colors.canvas-soft}`, text `{colors.ink}`, type `{typography.body-md}`, rounded `{rounded.md}` (`8px`), padding `10px 14px`, height `40px`, `1px` `{colors.hairline}` border.

**`text-input-focused`** — Focus state. Border shifts to `{colors.primary}` (`#00d992`).

**`cookie-consent-card`** — Floating consent banner on `{colors.canvas-soft}` with `{colors.hairline}` border, rounded `{rounded.lg}`, padding `{spacing.lg}` (`24px`).

### Tags / Badges

**`badge-pill`** — Small pill label for category tags. Background `{colors.canvas-soft}`, text `{colors.ink}`, type `{typography.caption}`, rounded `{rounded.pill}`, padding `4px 12px`.

**`badge-primary`** — Electric-green badge for "NEW", "BETA", or featured highlights. Background `{colors.primary}`, text `{colors.on-primary}`, type `{typography.caption-uppercase}`, rounded `{rounded.pill}`, padding `4px 12px`.

### Tab / Filter

**`category-tab`** + **`category-tab-active`** — Inactive: transparent background, `{colors.mute}` text. Active: `{colors.canvas-soft}` background, `{colors.ink}` text. Padding `8px 14px`, rounded `{rounded.md}`.

### CTA / Footer

**`cta-band-primary`** — Full-width `{colors.primary}` fill, `{colors.on-primary}` text, rounded `{rounded.lg}`, padding `64px`.

**`cta-band-dark`** — Pre-footer band on `{colors.canvas-soft}` with `{colors.hairline}` border, `{colors.ink}` text, rounded `{rounded.lg}`, padding `64px`.

**`footer`** — Dark footer closing every page. Background `{colors.canvas}`, text `{colors.mute}`, top border `{colors.hairline}`, vertical padding `64px`.

## Do's and Don'ts

### Do
- Anchor every page on the near-black canvas (`{colors.canvas}` — `#101010`) and step up to `{colors.canvas-soft}` (`#1a1a1a`) for cards and inputs.
- Reserve `{colors.primary}` (`#00d992`) for primary CTAs, active borders, and high-impact callout bands.
- Use Copernicus serif at weight `400` with negative letter-spacing for display headlines, paired with StyreneB / Inter for body and JetBrains Mono for code.
- Use `{rounded.sm}` (`6px`) for buttons and `{rounded.lg}` (`12px`) for content cards.
- Apply `{spacing.section}` (`96px`) between major bands.

### Don't
- Don't introduce a light-mode canvas or off-brand accent colors.
- Don't bold serif display weights (`700+`); keep display headlines at `400`.
- Don't use `{colors.primary}` as body paragraph text; use `{colors.primary-deep}` for inline links and `{colors.ink}` / `{colors.body}` for prose.
- Don't rely on heavy drop shadows; use `{colors.hairline}` borders and surface stepping.

## Responsive Behavior

### Breakpoints

| Name | Width | Key Changes |
|---|---|---|
| Mobile | < 768px | Hamburger nav; hero h1 64→32px; hero-illustration-card stacks below content; feature grids 1-up; connector tiles 2-up; pricing 1-up; footer 4 cols → 1 |
| Tablet | 768–1024px | Top nav stays horizontal but tightens; feature cards 2-up; connector tiles 3-up; pricing 2-up |
| Desktop | 1024–1440px | Full top-nav with all menu items; 3-up feature cards; 4-up or 6-up connector tiles; 3-up pricing tiers |
| Wide | > 1440px | Same as desktop with more outer breathing room; max content width caps at 1200px |

### Touch Targets
- `{component.button-primary}` and `{component.button-outline-on-dark}` at minimum `40 × 40px`.
- `{component.text-input}` height is `40px`.
- Connector tile entire card area is tappable (`>> 44px`).

### Collapsing Strategy
- Top nav collapses to hamburger at `< 768px`.
- Hero band's 6-6 grid collapses to single-column on mobile.
- Feature grids reduce columns rather than scaling cards down.
- Code-window cards retain code legibility by allowing horizontal scroll within the card rather than wrapping code lines.

## Iteration Guide

1. Focus on ONE component at a time. Reference its YAML key (`{component.feature-card}`, `{component.code-window-card}`).
2. Use `{token.refs}` everywhere — never inline hex.
3. Display headlines stay Copernicus serif `400` with negative tracking. Body stays StyreneB / Inter `400`.
4. Near-black canvas + `#1a1a1a` soft surface + `#00d992` electric green is the palette core.

## Known Gaps

- Copernicus and StyreneB are licensed typefaces and not available as free public web fonts; use the documented open-source substitutes (Cormorant Garamond / EB Garamond for serif; Inter for sans).
- Animation and transition timings are not in scope.
- Form validation error/success states beyond `{component.text-input-focused}` are not formalized yet.
