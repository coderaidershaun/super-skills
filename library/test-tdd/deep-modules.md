# Deep Modules

From "A Philosophy of Software Design":

- **Deep module** = small interface (few methods, simple params) + lots of implementation (complex logic hidden).
- **Shallow module** = large interface + thin implementation that only passes through. Avoid.

When you design interfaces, ask:

- Can I reduce number of methods?
- Can I simplify parameters?
- Can I hide more complexity inside?
