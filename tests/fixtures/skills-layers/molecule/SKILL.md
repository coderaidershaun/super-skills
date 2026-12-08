---
name: molecule
description: A molecule, which links only to atoms.
when_to_use: >
  Use when a test needs a molecule.
metadata:
  kind: method
  category: testing
  requires: [atom]
  open_when:
    - { skill: replacing-atom, when: "you need the other atom" }
---
A molecule.
