# BDD: bad and good scenarios

Examples for rules of `test-bdd-kit/SKILL.md`. Domain: order book of a trading app.

## Imperative vs declarative

Not:

```gherkin
Scenario: buy
  Given I open the app
  And I click "Trade"
  And I type "10" in field 2
  When I click "Submit"
  Then the database has a row in orders
```

Yes:

```gherkin
Scenario: Market buy larger than book depth is rejected
  Given best ask for BTC-USD is 50000 USD for 2 BTC
  And account holds 600000 USD
  When trader places market buy for 10 BTC
  Then order is rejected with "insufficient liquidity"
  And account still holds 600000 USD
```

Why: Not-version names UI clicks + database row. Yes-version names behavior + outcome that trader sees.

## One action per scenario

Not: `When trader places order and cancels it`.

Yes: two scenarios. "Trader places limit order" and "Trader cancels open order", each with own `Given`.

## Example table

```gherkin
Rule: Fee is 0.1% of notional, min 1 USD

Scenario Outline: Fee of a fill
  Given fill of <qty> BTC at <price> USD
  When fee is calculated
  Then fee is <fee> USD

  Examples:
    | qty  | price | fee  |
    | 1    | 50000 | 50   |
    | 0.01 | 50000 | 1    |
    | 0.001| 50000 | 1    |
```

## Failure scenario

```gherkin
Scenario: Order with unknown symbol is refused
  Given exchange lists only BTC-USD
  When trader places market buy for 1 DOGE-USD
  Then order is refused with code "unknown_symbol"
  And no order is sent to exchange
```

`Then` names what trader sees (refusal code). `And` names what must not occur, seen at public boundary.
