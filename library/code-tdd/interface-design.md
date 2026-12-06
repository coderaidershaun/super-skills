# Interface Design for Testability

TypeScript examples: read `code-tdd/interface-design-code.md`.

Good interfaces make testing natural:

1. **Accept dependencies, do not create them**

2. **Return results, do not produce side effects**

3. **Small surface area**
   - Fewer methods = fewer tests needed
   - Fewer params = simpler test setup
