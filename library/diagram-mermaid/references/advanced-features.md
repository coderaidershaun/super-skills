# Advanced Mermaid Features

Configuration, themes, layout, look, links, export, accessibility, and HTML embed. Node, link, and class styling of flowcharts: `diagram-mermaid/references/flowcharts.md`.

## Frontmatter Configuration

Put YAML config at top of diagram, before diagram type. Frontmatter replaces the old `%%{init: ...}%%` directive.

```mermaid
---
config:
  theme: base
  look: classic
  layout: dagre
  themeVariables:
    primaryColor: "#ff6b6b"
    primaryTextColor: "#fff"
    primaryBorderColor: "#d63031"
    lineColor: "#74b9ff"
    secondaryColor: "#00b894"
    tertiaryColor: "#fdcb6e"
    background: "#f0f0f0"
    mainBkg: "#ffffff"
    textColor: "#333333"
    nodeBorder: "#333333"
    clusterBkg: "#f9f9f9"
    clusterBorder: "#666666"
---
flowchart TD
    A --> B --> C
```

## Themes

- `default` - Standard blue theme
- `forest` - Green earth tones
- `dark` - Dark mode friendly
- `neutral` - Grayscale, good for print
- `base` - Only theme whose `themeVariables` you can change

## Layout Options

- `layout: dagre` - Default.
- `layout: elk` - Fewer crossed lines in large diagrams. Needs a renderer that registers `@mermaid-js/layout-elk`.

```mermaid
---
config:
  layout: elk
  elk:
    mergeEdges: true
    nodePlacementStrategy: BRANDES_KOEPF
---
flowchart TD
    A --> B
```

**ELK node placement strategies:** `SIMPLE`, `NETWORK_SIMPLEX`, `LINEAR_SEGMENTS`, `BRANDES_KOEPF` (default).

## Look Options

- `look: classic` - Traditional Mermaid style.
- `look: handDrawn` - Sketch-like style. Needs Mermaid v11 or later.

## Click Events and Links

```mermaid
flowchart LR
    A[GitHub]
    B[Documentation]

    click A "https://github.com" "Tooltip: Go to GitHub"
    click B "https://mermaid.js.org" "Tooltip: View Docs"

    A --> B
```

The second string is the tooltip. GitHub does not run click links in rendered Markdown.

## Subgraph Styling

```mermaid
flowchart TB
    subgraph Frontend
        A[Web App]
    end

    subgraph Backend
        C[API]
    end

    A --> C

    style Frontend fill:#e3f2fd,stroke:#2196f3,stroke-width:2px
    style Backend fill:#fff3e0,stroke:#ff9800,stroke-width:2px
```

## SVG Export Options

```bash
# Custom dimensions
mmdc -i diagram.mmd -o output.svg -w 1920 -H 1080

# Background color, or "transparent"
mmdc -i diagram.mmd -o output.svg -b "#ffffff"
```

## Accessibility

Give each diagram a title and a description for screen readers:

```mermaid
flowchart TD
    accTitle: Order flow
    accDescr: A customer places an order, then the system checks stock and takes payment.
    A[Place order] --> B[Check stock] --> C[Take payment]
```

- Do not rely only on color to convey meaning. Put the meaning in the label also.
- Use high contrast between text and fill.

## HTML Embed

```html
<!DOCTYPE html>
<html>
<head>
    <script type="module">
        import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs';
        mermaid.initialize({ startOnLoad: true, theme: 'dark', look: 'handDrawn' });
    </script>
</head>
<body>
    <pre class="mermaid">
        flowchart LR
            A --> B
    </pre>
</body>
</html>
```
