# BDD: TypeScript

TypeScript form of rules in `test-bdd-kit/SKILL.md`.

- [ ] Acceptance test drives public entry: exported function, HTTP route, or CLI.
- [ ] `describe` = rule. `it` = scenario name in plain words.
- [ ] Given, When, Then = small helper functions in test file. Body of `it` reads as scenario.
- [ ] Example table = `it.each` over rows.
- [ ] IF repo already uses `@cucumber/cucumber`, THEN put scenarios in `.feature` files with it. ELSE do not add it.

```ts
describe("Orders with unknown symbols are refused", () => {
  it("refuses a market buy for an unknown symbol", async () => {
    const exchange = givenExchangeLists(["BTC-USD"]);
    const reply = await whenTraderBuys(exchange, "DOGE-USD", 1);
    thenRefusedWith(reply, "unknown_symbol");
    expect(exchange.sentOrders()).toEqual([]);
  });
});
```
