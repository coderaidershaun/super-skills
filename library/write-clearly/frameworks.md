# Frameworks

Words, steps, rules: `write-clearly/SKILL.md`.

- One section with line `Reader asks` = one framework. Sections are in order of choice: first section wins a tie.
- `Reader asks`: question that framework answers. You choose framework by it.
- Example = framework after fill. Its facts are not real. Never copy a fact of an example into result.

## Slots

Join words: words of framework between slots: "which", "by", "so that".

- [ ] Slot with `|` gives fixed values. Use the value that text states. IF text states none, THEN slot is empty.
- [ ] Framework with steps, options, or problems: use its sentences one time for each step, option, or problem of text.
- [ ] IF text names its options or problems ("option B", "F2"), THEN use those names, not "Option 1".
- [ ] IF text says that there is none ("no test failed"), THEN write that. It is a fact.
- [ ] Empty slot = text holds no fact that answers question of slot. Remove slot + its join words. Words that stay must be a full sentence.
- [ ] Sentence of framework with no filled slot: remove it. Put no sentence in its place.
- [ ] Do not name an empty slot in result. Reader does not miss a fact that text does not hold.
- [ ] Exception: framework `warning`, slots for damage and for repair. Reader must know what a warning leaves open. IF one of them is empty, THEN last sentence of that part says: "The report does not say <what>."
- [ ] "The report" = word for what text is: report, answer, log, message. IF you wrote text, THEN write: "We do not know <what>."
- [ ] "The report" says or shows. It does not act: it does not test, change, or decide.
- [ ] IF filled sentence does not read well, THEN change join words. Keep order of slots.
- [ ] IF filled sentence has more than 25 words, THEN divide it at join words. A longer sentence is hard to read.
- [ ] "You" in framework = reader. "We" in framework = persons who did the work. IF you are not one of them + text names them, THEN write that name: "the engineer".

## Worked example

Text, answer of a model:

> Recon v2 kicked off, nightly cron. Diffs inv totals vs pmts recvd, 4,200 invs/run, flags underpay > $5.

Line of step 3: `job Recon v2: run`.

Fill: text holds no fact for `[what database]`. So result does not name that slot. "4,200 invoices" fits no slot: detail sentence.

Result:

> We are running the nightly job Recon v2, which compares the total of each invoice with the payments received. We run it so that we can find each payment that is more than $5 too low. Each run reads 4,200 invoices.

## warning

Reader asks: What must I not do, and what damage occurs if I do it?

Only for a warning of text: text tells a person not to do an action, or gives a condition for it.

Framework: [WARNING | CAUTION]: Do not [what action] until [what condition]. If you do, [what damage occurs], and you [can | cannot] repair it. Instead, [what safe action].

Example: CAUTION: Do not run the cleanup script until the backup of tonight is complete. If you do, the script deletes the order history of 2023, and you cannot repair it. Instead, run `cleanup --year 2023` after the backup message shows.

First slot: IF persons can get injuries, THEN write WARNING. ELSE write CAUTION: only equipment, data, or funds can get damage. This slot is never empty.

IF reader is not the person who does the action, THEN name that person. Example: "The night shift must not run the cleanup script until the backup of tonight is complete."

## decision

Reader asks: What must I decide, and what are the options?

Framework: You must decide by [when] [what question], because [why by then]. Option 1 is [option]: it gives [what gain] and costs [what cost]. Option 2 is [option]: it gives [what gain] and costs [what cost].

Example: You must decide by Thursday whether to renew the hosting contract, because the price increases by 20% after that day. Option 1 is a contract of 3 years: it gives the lowest price and costs the freedom to leave. Option 2 is a contract of 1 year: it gives the freedom to leave after 12 months and costs $4,000 more each year.

## request

Reader asks: What do you ask me to do, and by when?

Framework: We ask you to [do what] by [when], so that [what it lets us do]. For this, you need [what input or access]. If you do not do it by then, [what occurs].

Example: We ask you to approve the invoice run of March by Wednesday at 12:00, so that we pay 310 suppliers on time. For this, you need the approval page of the payments tool. If you do not approve by then, the suppliers get their money one week late.

## task-report

Reader asks: You did what I asked. What is the result?

Framework: You asked us to [what request]. We [did what], and the result is [what result]. We made sure of the result with [what proof]. We did not do [what part], because [reason]. You must now [what action].

Example: You asked us to remove the duplicate customers from the mailing list. We merged 1,240 duplicate records, and the result is a list of 18,760 customers with one record each. We made sure of the result with a search for each email address that occurs two times, which found none. We did not merge 35 records with the same name and different addresses, because they can be different persons. You must now decide what we do with those 35 records.

## status

Reader asks: Where is the work now?

Framework: [What work] is [not started | in progress | stopped | complete]. So far, [who] completed [what part]. [What part] remains. The next step is [what step], which [who] does by [when].

Example: The move of the customer database to the new server is in progress. So far, the data team completed 14 of the 20 tables. Six tables remain. The next step is the `orders` table, which the data team copies by Friday.

## change

Reader asks: What did you change, and what is different now?

Framework: We changed [what thing] from [old behavior] to [new behavior], so that [what result]. The change is in [where]. It does not change [what stays the same].

Example: We changed the export from one file per page to one file per report, so that a manager downloads a report in one step. The change is in `src/export/report.py`. It does not change the format of the file.

## review

Reader asks: Is the work good, and what must change?

Framework: [Who] reviewed [what work], and the verdict is [what verdict]. The review found [how many] problems: [how many of each level]. Problem [label] is in [where]: [what is wrong], so [what damage occurs]. The fix is [what fix]. The review confirmed that [what is correct].

Example: The security team reviewed the new login page, and the verdict is "repair, then release". The review found 3 problems: 1 serious and 2 small. Problem 1 is in the password reset: the link stays valid for 30 days, so a stranger with an old email can open the account. The fix is to end the link after 1 hour. The review confirmed that the page stores no password as plain text.

## test-result

Reader asks: Did it pass, and what does that show?

Framework: We tested [what] with [what method] on [what data]. [How many] of [how many] cases passed. The cases that failed are [which cases], and they fail because [what cause]. This result shows that [what the text concludes].

Example: We tested the new price calculator with a comparison to the old calculator, on the 12,000 orders of last month. 11,994 of the 12,000 orders passed. The 6 orders that failed each have two discount codes, and they fail because the new calculator applies only the first code. This result shows that the new calculator is ready for orders with one code, and not ready for orders with two codes.

## fault

Reader asks: What is broken, and why?

Framework: [What thing] [what it does wrong] [in what condition or since when]. [Who] sees [what symptom]. The cause is [what cause]. The fix is [what fix], and [who] [applied it | did not apply it yet].

Example: The login page fails when a password contains the character `&`. The user sees the message "Invalid request". The cause is that the page sends the password with no encoding. The fix is to encode the password before the page sends it, and the web team did not apply it yet.

## incident

Reader asks: What failed, whom did it affect, and is it over?

Framework: On [when], [what service] failed for [how long]. The failure affected [whom], who [what they saw or lost]. The cause was [what cause]. We stopped the failure with [what action]. To prevent it, we will [what change] by [when].

Example: On 3 March at 09:10, card payments failed for 42 minutes. The failure affected about 1,300 customers, who saw an error at checkout. The cause was a certificate that expired. We stopped the failure with a new certificate. To prevent it, we will add an alert 30 days before each certificate expires, by 14 March.

## run

Reader asks: What runs now, how, and why?

Framework: We are running [what] which takes [what approach] by pulling from [what database] so that we can [gain what insight].

Example: We are running a nightly check of open invoices, which compares each total with the payments received by pulling from the `billing` database. We run it so that we can find each customer who paid too little.

The filled sentence had more than 25 words. So the example divides it at "so that".

## business

Reader asks: What does this business do, and for what result?

Framework: The business provides [what service] by connecting customers to [what solutions] through using [what tech stack] so that we can [achieve what result].

Example: The business provides trading services to connect customers to DeFi products automatically so that we can reduce the amount of human time needed.

The text of this example named no tech stack. It said only that the connection is automatic. So that slot holds one word, and the join words changed to fit.

## system

Reader asks: How does it work?

Framework: [What system] takes [what input] from [what source] and makes [what output] for [whom]. It works in [how many] steps. First, it [step]. Then it [step]. Last, it [step]. The most important part is [what part], because [reason].

Example: The alert service takes temperature values from 200 warehouse sensors and makes text messages for the shift manager. It works in 3 steps. First, it reads each sensor one time each minute. Then it compares each value with the limit of its room. Last, it sends a message when a room stays above its limit for 5 minutes. The most important part is the wait of 5 minutes, because it prevents a message for each open door.

## definition

Reader asks: What does this term mean?

Framework: [Term] is [what type of thing] that [what it does]. For example, [one example]. It is not [what people confuse it with], which is [what that other thing is].

Example: A cache is a store of answers that a program keeps, so that it does not calculate the same answer two times. For example, a weather page keeps the forecast of today for 10 minutes and shows that copy to each visitor. A cache is not a backup, which is a copy that you keep to restore data after a loss.

## how-to

Reader asks: How do I do it?

Framework: To [reach what goal], you need [what you must have first]. Do these steps:

1. [Step.]
2. [Step.]
3. [Step.]

You know that it worked when [what you see]. If [what problem] occurs, [what to do].

Example: To add a new member to the shared drive, you need the email address of the member and the role "Owner" on the drive. Do these steps:

1. Open the drive and select "Manage members".
2. Type the email address and select the role "Editor".
3. Select "Send".

You know that it worked when the list shows the member with the word "Pending". If the drive refuses the address, ask the IT desk to add the domain of the member to the list of approved domains.

## finding

Reader asks: What does the data show?

Framework: We studied [what data] from [what source] for [what period]. We found that [what finding]: [number that shows it]. The likely cause is [what cause], which we [confirmed | did not confirm]. This is important because [what it changes].

Example: We studied 18,000 support tickets from the help desk for the last 6 months. We found that one product causes most refund requests: 61% of them name the travel kettle. The likely cause is its lid, which we did not confirm. This is important because one repair of one product can remove more than half of the refund work.

## research

Reader asks: What is the answer to the question, and how sure is it?

Framework: The question was [what question]. The answer is [what answer]. The sources are [what sources], and they [agree | disagree] on [what point]. We are [sure | not sure] of the answer, because [reason]. We do not know yet [what].

Example: The question was whether remote workers leave the company sooner than office workers. The answer is no: both groups stay about 3.1 years. The sources are the staff records of 2019 to 2024 and two exit surveys, and they agree on the length of stay. We are sure of the answer, because the records hold all 840 persons who left. We do not know yet why each group leaves.

## comparison

Reader asks: How do these options differ?

Framework: [Option A] and [option B] both [what they share]. They differ in [what measure]: [value of A] against [value of B]. [Option A] is better when [condition]. [Option B] is better when [condition].

Example: The hosted database and the self-run database both hold our 40 GB of data and make a backup each day. They differ in cost and effort: $900 each month with no maintenance, against $300 each month with about 6 hours of maintenance. The hosted database is better when the team has no free hours. The self-run database is better when low cost is most important.

## recommendation

Reader asks: What do you recommend, and why?

Framework: We recommend [what action], because [main reason]. We rejected [what alternative], because [reason]. Our choice costs [what cost or risk].

Example: We recommend the smaller supplier, because it delivers in 2 days and the larger supplier needs 9 days. We rejected the larger supplier, because its minimum order is 500 units. Our choice costs 6% more for each unit.

## estimate

Reader asks: How much or how long, and how sure?

Framework: We estimate that [what work] takes [how long or how much], with a range of [low] to [high]. The estimate comes from [what basis]. It increases if [what condition]. It does not include [what].

Example: We estimate that the office move takes 6 work days, with a range of 5 to 9 days. The estimate comes from the move of the south office last year, which had the same size. It increases if the new elevator is not ready. It does not include the installation of the phones.

## risk

Reader asks: What can go wrong, and what do we do about it?

Framework: There is a risk that [what event] if [what condition]. The result is [what damage] for [whom or what]. The risk is [high | medium | low], because [reason]. We decrease it with [what measure]. We do not know yet [what].

Example: There is a risk that the supplier delivers late if the port strike continues after June. The result is 3 weeks with no stock of our two most popular products. The risk is high, because the two sides stopped their talks last week. We decrease it with an order for 4 more weeks of stock now. We do not know yet what the storage costs.

## plan

Reader asks: What do we do, in what order, and when is it complete?

Framework: The goal is [what end state] by [when]. We reach it in [how many] steps. First, [who] [does what]. Then [who] [does what]. Last, [who] [does what]. The plan is complete when [what proof]. It needs [what condition].

Example: The goal is one shared calendar for all 3 offices by 1 June. We reach it in 3 steps. First, each office exports its calendar. Then the IT team merges the exports into one calendar. Last, each office moves to the new calendar. The plan is complete when each entry of the old calendars shows in the new calendar. It needs the export of the north office by 15 April.

## discussion

Reader asks: What did they agree?

Framework: [Who] discussed [what question], because [why it is important now]. They agreed [what]. They did not agree on [what]. Next, [who] [does what] by [when].

Example: The sales team and the support team discussed who answers questions about refunds, because customers wait 3 days for an answer now. They agreed that the support team answers each refund question below $100. They did not agree on who answers the larger refunds. Next, the two team leads write a rule for the larger refunds by 20 June.

## hand-off

Reader asks: What must I know to continue this work?

Framework: [Who] gives [what work] to [whom]. Complete: [what part]. Not complete: [what part]. The next step is [what step]. The work is in [where]. Be careful with [what trap], because [reason]. Ask [whom] about [what].

Example: The day shift gives the price update of this year to the night shift. Complete: the new prices of 1,900 of the 2,400 products are in the system. Not complete: the 500 products of the garden range. The next step is to load the file `garden-prices.csv`. The work is in the shared folder `prices/current`. Be careful with products that have two sizes, because each size has its own row. Ask the pricing lead about each price above $500.

## No framework fits

Build a framework of the same form as the frameworks above. It is for this result only.

1. Write its line `Reader asks`: the question that reader has about subject.
2. Write 1 to 7 sentences that answer that question, in the order in which reader needs them. Put a slot at each place where a fact of text goes. One slot asks one question: `[what limit]`.
3. Write the framework below its line of step 3 of procedure. Then fill it as each other framework.

Example. Text gives the terms of a contract. Reader asks: What do I get, what do I pay, and how do I end it?

Framework: [Who] gives you [what] for [what price] each [what period]. The contract runs until [when]. To end it, you [do what] before [when].

Filled: The gym gives you access to all 3 halls for $40 each month. The contract runs until 31 December. To end it, you send a letter to the front desk before 30 November.
