---
name: code-go-modules
description: How to lay out the modules of a Go service.
when_to_use: Use when a task builds a Go service.
metadata:
  kind: method
  category: design
  claims:
    activity: [build]
  scope: { languages: [go] }
  placement: full
---
# Go modules

One package for each job of the service.
