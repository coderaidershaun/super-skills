# Evidence for orchestration patterns (checked 2026-12-08)

V = VERIFIED (I opened the page; quotes come from it). U = UNVERIFIED (search snippet or secondary summary only). Numbers in [brackets] point to the bibliography.

## 0. Cross-cutting findings
- **The harness often matters as much as the model.** Model rankings flip between harnesses. "Model rankings reverse across harnesses... A model's own vendor harness is not reliably its best" [9, V]. Among frontier-capable models, "performance variance is governed more by harness configuration than by model choice" [10, V].
- **Many reported multi-agent gains come from extra compute.** Single agents "consistently match or outperform MAS on multi-hop reasoning tasks when reasoning tokens are held constant" [17, V]. Auto-designed multi-agent systems "consistently underperform CoT-SC despite being up to 10x more expensive" [18, V].
- **Task structure decides the outcome.** Across 180 configurations, multi-agent setups ranged from "+80.8% on decomposable financial reasoning to -70.0% on sequential planning" [15, V]. On PlanCraft, "every multi-agent variant we tested degraded performance by 39-70%." A predictor built from task properties picked the best architecture for 87% of unseen configurations [16, V]. A reported ~45% single-agent saturation threshold appears only in an alphaxiv summary [U].
- **Vendors say: start simple.** Anthropic: "finding the simplest solution possible, and only increasing complexity when needed" [2, V]. OpenAI: "maximize a single agent's capabilities first... often a single agent with tools is sufficient" [4, V].

## 1. Single agent, freehand (minimal harness)
**For**
- Freehand: +5.1 pp and 49% lower cost with frontier models [1, given].
- With the same frontier backbone and time budget, elaborate harnesses did not beat a minimal coding agent. The authors say the extra harness "yields poor returns for current MLE benchmarks" [11, V].
- "Complex harnesses provide diminishing marginal gains on SWE-style issue repair as model capability improves" [12, V].
- Models that are good at bash can work bash-only and "achieve substantially lower cost, especially on command-line-centric tasks" [13, V].
- "Programmatic tool calling matches or exceeds native JSON tool calling in 11 of 14 models on BFCL v4" [24, V].
- Anthropic's SWE-bench scaffold for Claude 3.5 Sonnet aimed "to give as much control as possible to the language model itself" [3, U].

**Against**
- Context length degrades performance: "model performance consistently degrades with increasing input length" [27, V]. One long freehand session runs into this.
- "Getting agents to make consistent progress across multiple context windows remains an open problem." Anthropic's fix adds structure: an initializer agent plus a progress file and git [6, V].

## 2. Single agent with a heavier harness or checklist
**For (weaker or lower-tier models)**
- Freehand found lower-tier models do 5-7 pp better with first-party harnesses [1, given].
- "Predefined tools improve performance for models with weaker bash proficiency" [13, V].
- Harnesses built by a stronger model nearly doubled a weaker target's score (0.49 to 0.91), and "weaker target models receive the largest gains." The gains came from "offloading unstable model reasoning into deterministic code" [14, V].
- Data-agent "context layers demonstrate strong promise," though the authors predict they "will increasingly be subsumed by the model itself" [25, V].
- Adding a critic is a cheap form of harness. "Independent review by a critic offers a more favorable accuracy-cost tradeoff," with +5.9 to 9.5 points on Terminal-Bench. Completion gates "may substantially increase cost" [21, V].

**Against**
- Frontier models do worse under prescriptive prompts and tools [1, 11, 12].
- Self-evolving harnesses forget: "evolution on a subsequent dataset can substantially undermine the performance on previously seen datasets." One SWE-Bench score fell from 94.0% to 32.0% [26, V].
- Harness search gave no gain on a stronger model [U: Task-CoEvolve, arXiv 2608.20169].

**Crossover point:** No source names a numeric threshold. Freehand calls for future work to map it [1]. Fan et al. tie it to bash proficiency [13]. Hu et al. say "Harness effectiveness depends jointly on model capability and task type" [12, V].

## 3. Fan-out / fan-in (parallel sub-agents)
**For**
- A multi-agent setup with an Opus 4 lead and Sonnet 4 subagents "outperformed single-agent Claude Opus 4 by 90.2%" on Anthropic's internal research eval. Token usage explained 80% of BrowseComp variance [5, V].
- Centralized coordination gave +80.9% on Finance-Agent, a parallelizable task [16, V].
- In the Illusion study, context separation alone (Simple-MAS) delivered nearly all of the gain [U, NeurIPS slides snippet for 18].

**Against**
- Multi-agent runs use about "15× more tokens than chats." Anthropic says "Early agents made errors like spawning 50 subagents for simple queries" and "most coding tasks involve fewer truly parallelizable tasks than research" [5, V].
- Effort rule from the same post: "Simple fact-finding requires just 1 agent with 3-10 tool calls" [5, V].
- Equal-compute studies favour a single agent [17, 18, V].

## 4. Sequential pipeline
**For**
- Agentless (localize, then repair, then validate, with no agent loop) reached "the highest performance (32.00%...)" on SWE-bench Lite at $0.70 per issue, which beat 2024 open-source agents [19, V].

**Against**
- On sequential planning, every multi-agent split lost 39-70% [16, V]. A pipeline of different agents fragments the reasoning.
- Hand-off loss: Cognition says to "Share context, and share full agent traces, not just individual messages" and warns that "Actions carry implicit decisions, and conflicting decisions carry bad results" [7, V].
- A fixed pipeline "fix[es] the decomposition before execution begins" [23, V].

## 5. Challenger / adversarial reviewer (a second model)
**For**
- Self-preference is measurable: there is a "linear correlation between self-recognition capability and the strength of self-preference bias" [28, V]. This is the main reason to use a different-vendor reviewer.
- Self-correction without outside feedback fails: "LLMs struggle to self-correct their responses without external feedback" [30, V].
- One same-model fresh-context review plus one cross-model review caught more planted errors than two same-model reviews: "56.7% vs. 42.7%; Holm-adjusted p=.006" [22, V].
- Critic review gives +5.9 to 9.5 points on Terminal-Bench [21, V].

**Against**
- "a top-tier cross-model reviewer is not significantly different in F1 from same-model review." Also, "A lightweight cross-model reviewer scores no higher than same-model review" [22, V]. The reviewer's capability matters more than its vendor.
- Harmful self-preference shows up mainly when the evaluator is also wrong, and long chain-of-thought reduces it [U, arXiv 2504.03846].

## 6. Builder-reviewer-verifier
**For**
- AgentCoder uses a programmer, a test designer and a test executor. It reached 96.3% on HumanEval and 91.8% on MBPP pass@1 with fewer tokens (56.9K/66.3K vs 138.2K/206.5K) than earlier state of the art [20, V].
- "architectures without centralized verification tend to propagate errors more." Independent agents amplified errors 17.2x versus 4.4x for centralized ones [15, 16, V].
- MAST classes task verification as one of three root failure categories [8, V].

**Against**
- Completion gates can cost a lot [21, V].
- In agent teams, "implementers and verifiers plateau beyond four workers" [29, V].

## 7. Debate
**For**
- Multi-agent debate "improves the factual validity of generated content" (Du et al. 2023) [31, V].
- Using models from different families is a "universal antidote to consistently improve current MAD frameworks" [33, V].

**Against**
- "Majority Voting alone accounts for most of the performance gains typically attributed to MAD." The authors show debate alone is a martingale, so it does not raise expected correctness [32, V].
- "MAD often fail to outperform simple single-agent baselines such as Chain-of-Thought and Self-Consistency" [33, V].
- At an equal number of responses, debate does worse than self-consistency [U: search snippet on 30; the abstract I opened does not say this].

## 8. Best-of-N / swarm with selection by test
**For**
- Repeated sampling raised SWE-bench Lite solves from 16% to 56% at 250 samples [34, V].
- CodeMonkeys "resolves 57.4% of issues from SWE-bench Verified using a budget of approximately 2300 USD." Selecting over other systems' edits reached 66.2% [35, V].

**Against**
- Without an automatic verifier, majority voting and reward models "plateau beyond several hundred samples" [34, V]. Best-of-N only pays when a test or oracle can pick the winner.
- Coding-agent teams "outperform solo agents but cost three to seven times as much" [29, V].

## 9. Executor-advisor
**For**
- Haiku with an Opus advisor scored 41.2% on BrowseComp vs 19.7% solo. Sonnet with an Opus advisor gained 2.7 pp on SWE-bench Multilingual at 11.9% lower cost (2026-04-09) [36, V].
- The executor gets "close to advisor-solo quality while the bulk of token generation occurs at executor-model rates" [37, V].
- A strong lead with cheap planners got "47.5% of the reward gain of an all-strong team for 13.9% of the extra cost" [29, V].

**Against**
- The advisor docs call it "a weaker fit for single-turn Q&A... or workloads where every turn genuinely requires the advisor model's full capability." Haiku plus an advisor still costs more than Haiku alone [37, V].
- "Cheap implementers lower reward" [29, V].

## 10. Hierarchical (orchestrator, then leads, then workers)
**For**
- HTN-Orchestrate scored 89.73% on BrowseComp, 2.45 pp above a flat Agent Team on the same base model [23, V].
- Centralized coordination contains error amplification (4.4x vs 17.2x) [16, V].

**Against**
- Automatically generated architectures show "architectural bloat that prioritizes superficial complexity" [18, V].
- MAST found 14 failure modes across 1,600+ traces, including inter-agent misalignment [8, V].
- Every added layer is another hand-off [7, V].

## 11. Long-lived leads
**For**
- Persistent state (a progress file plus git) lets fresh sessions resume work [6, V].

**Against**
- Context rot sets in as context grows [27, V]. Later sessions "declare the job done" too early [6, V].
- **Evidence gap:** I found no controlled study that compares long-lived leads with fresh, short-lived leads.

## 12. Model routing (cheap vs frontier)
**For**
- FrugalGPT can "match the performance of the best individual LLM (e.g. GPT-4) with up to 98% cost reduction" [38, V].
- RouteLLM "reduces costs-by over 2 times in certain cases... without compromising the quality" [39, V].
- Anthropic: send "easy/common questions to smaller, cost-efficient models" [2, V].
- Heterogeneous teams came within 1.4 pts of a strong homogeneous team at 70% lower cost [29, V].

**Against**
- Cheap implementers lower reward [29, V]. "higher cost does not reliably buy a higher score," and the harness can change which model wins [9, V].

## 13. Does any 2026 source test freehand-style orchestration for multi-agent systems?
**No.** I found no paper that ablates a minimal harness against a heavy harness inside a multi-agent orchestrator. The nearest is Samway et al. [29]: bash-only, mini-SWE-agent-style teams with minimal delegation prompting. Freehand itself studies a single agent [1].

## Bibliography
1. Zeng et al. "Freehand: The Bitter Lesson Comes to Agent Harnesses." arXiv 2612.02442, 2026-12-01. https://arxiv.org/abs/2612.02442 (given)
2. Anthropic (E. Schluntz, B. Zhang). "Building effective agents." 2024-12-19. https://www.anthropic.com/engineering/building-effective-agents
3. Anthropic. "Raising the bar on SWE-bench Verified with Claude 3.5 Sonnet." 2025-01 (U, snippet only). https://www.anthropic.com/news/swe-bench-sonnet
4. OpenAI. "A practical guide to building agents." PDF, c. 2025-04. https://cdn.openai.com/business-guides-and-resources/a-practical-guide-to-building-agents.pdf
5. Anthropic (Hadfield et al.). "How we built our multi-agent research system." 2025-06-13. https://www.anthropic.com/engineering/multi-agent-research-system
6. Anthropic (J. Young). "Effective harnesses for long-running agents." 2025-11-26. https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents
7. Cognition (W. Yan). "Don't Build Multi-Agents." 2025-06-12. https://cognition.com/blog/dont-build-multi-agents
8. Cemri et al. "Why Do Multi-Agent LLM Systems Fail?" arXiv 2503.13657, 2025-03 (v3 2025-10). https://arxiv.org/abs/2503.13657
9. Li et al. "Finding the Right Fit: Model-Harness Interactions across Agent Tasks." arXiv 2610.00917, 2026-10-01. https://arxiv.org/abs/2610.00917
10. Zhang et al. "Stop Comparing LLM Agents Without Disclosing the Harness." arXiv 2605.23950, 2026-05-07. https://arxiv.org/abs/2605.23950
11. Brilliantov, Hernández-Cano, Abbé. "How Much of a Harness Does a Strong Agent Need for Autonomous ML Engineering?" arXiv 2609.40303, 2026-09-30. https://arxiv.org/abs/2609.40303
12. Hu et al. "Beyond the Model: Demystifying Harness Effects in Software Engineering Agents." arXiv 2609.32459, 2026-09-26. https://arxiv.org/abs/2609.32459
13. Fan et al. "An Empirical Study of Harness Design for Coding Agents." arXiv 2609.20804, 2026-09-17. https://arxiv.org/abs/2609.20804
14. Qian et al. (Salesforce). "AI4AI at Test-Time: Strong-to-Weak Capability Transfer via Harnesses." arXiv 2608.12307, 2026-08-12. https://arxiv.org/abs/2608.12307
15. Kim et al. "Towards a Science of Scaling Agent Systems." arXiv 2512.08296, 2025-12 (v3 2026-04-08). https://arxiv.org/abs/2512.08296
16. Google Research (Y. Kim, X. Liu). "Towards a science of scaling agent systems: When and why agent systems work." 2026-01-28. https://research.google/blog/towards-a-science-of-scaling-agent-systems-when-and-why-agent-systems-work/
17. Tran, Kiela. "Single-Agent LLMs Outperform Multi-Agent Systems on Multi-Hop Reasoning Under Equal Thinking Token Budgets." arXiv 2604.02460, 2026-04-02. https://arxiv.org/abs/2604.02460
18. Jwalapuram et al. (Salesforce et al.). "The Illusion of Multi-Agent Advantage." arXiv 2606.13003, 2026-06-11. https://arxiv.org/abs/2606.13003
19. Xia et al. "Agentless: Demystifying LLM-based Software Engineering Agents." arXiv 2407.01489, 2024-07-01. https://arxiv.org/abs/2407.01489
20. Huang et al. "AgentCoder." arXiv 2312.13010, 2023-12 (v3 2024-05). https://arxiv.org/abs/2312.13010
21. Zhang et al. "Rethinking Verification in Agent Harnesses." arXiv 2610.34577, 2026-10-25. https://arxiv.org/abs/2610.34577
22. Song. "When Does a Second Model Help? Cross-Model Review in LLM Verification." arXiv 2610.01471, 2026-10-01. https://arxiv.org/abs/2610.01471
23. Deng et al. "HTN-Orchestrate." arXiv 2610.22195, 2026-10-15. https://arxiv.org/abs/2610.22195
24. Patel et al. "The Bitter Lesson of Tool Calling." arXiv 2608.06370, 2026-08-06. https://arxiv.org/abs/2608.06370
25. Patel et al. "What Happens When the Model Eats the Stack?" arXiv 2609.03141, 2026-09-02. https://arxiv.org/abs/2609.03141
26. Zhao, Zhang, Li. "Can Coding Agents Sustain Continual Evolution without Forgetting?" arXiv 2611.03219, 2026-11-02. https://arxiv.org/abs/2611.03219
27. Chroma (Hong, Troynikov, Huber). "Context Rot." 2025-07-14. https://www.trychroma.com/research/context-rot
28. Panickssery, Bowman, Feng. "LLM Evaluators Recognize and Favor Their Own Generations." arXiv 2404.13076, 2024-04-15. https://arxiv.org/abs/2404.13076
29. Samway et al. "Scaling Inference-Time Compute with Teams of Coding Agents." arXiv 2610.17471, 2026-10-12. https://arxiv.org/abs/2610.17471
30. Huang et al. "Large Language Models Cannot Self-Correct Reasoning Yet." arXiv 2310.01798, ICLR 2024. https://arxiv.org/abs/2310.01798
31. Du et al. "Improving Factuality and Reasoning in Language Models through Multiagent Debate." arXiv 2305.14325, 2023-05-23. https://arxiv.org/abs/2305.14325
32. Choi, Zhu, Li. "Debate or Vote." arXiv 2508.17536, NeurIPS 2025, 2025-08-24. https://arxiv.org/abs/2508.17536
33. Zhang et al. "Stop Overvaluing Multi-Agent Debate." arXiv 2502.08788, 2025-02 (v3 2025-06). https://arxiv.org/abs/2502.08788
34. Brown et al. "Large Language Monkeys." arXiv 2407.21787, 2024-07-31. https://arxiv.org/abs/2407.21787
35. Ehrlich et al. "CodeMonkeys." arXiv 2501.14723, 2025-01-24. https://arxiv.org/abs/2501.14723
36. Anthropic. "The advisor strategy: Give agents an intelligence boost." 2026-04-09. https://claude.com/resources/articles/the-advisor-strategy
37. Anthropic. "Advisor tool" (docs). Accessed 2026-12-08. https://platform.claude.com/docs/en/agents-and-tools/tool-use/advisor-tool
38. Chen, Zaharia, Zou. "FrugalGPT." arXiv 2305.05176, 2023-05-09. https://arxiv.org/abs/2305.05176
39. Ong et al. "RouteLLM." arXiv 2406.18665, 2024-06-26. https://arxiv.org/abs/2406.18665
