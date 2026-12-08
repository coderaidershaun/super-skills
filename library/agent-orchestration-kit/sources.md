# Sources

Sibling file of `agent-orchestration-kit/SKILL.md`. Each number in brackets in this skill points here.

Marks: **V** = page opened and finding read on 2026-12-08. **V\*** = vendor guide read on 2026-12-08 for a sibling model or the whole family. Items 1-39: research report of 2026-12-08; each is V unless marked U (search snippet only). Items 40-52: vendor guides and studies that the prompt research of super-code (item 52) read on 2026-12-08. Verbatim quotes for items 1-39: docs/research/orchestration-evidence.md in the super-skills repository.

## Studies and engineering reports

1. Zeng et al. "Freehand: The Bitter Lesson Comes to Agent Harnesses." arXiv 2612.02442, 2026-12-01. https://arxiv.org/abs/2612.02442 V (read in full) Scope: Terminal-Bench 4 + other agent benchmarks, `high` effort, single agent; harness swap, not brief.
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
14. Qian et al. (Salesforce). "AI4AI at Test-Time: Strong-to-Weak Capability Transfer via Harnesses." arXiv 2608.12307, 2026-08-12. https://arxiv.org/abs/2608.12307 Scope: four Theory-of-Mind benchmarks.
15. Kim et al. "Towards a Science of Scaling Agent Systems." arXiv 2512.08296, 2025-12 (v3 2026-04-08). https://arxiv.org/abs/2512.08296
16. Google Research (Y. Kim, X. Liu). "Towards a science of scaling agent systems: When and why agent systems work." 2026-01-28. https://research.google/blog/towards-a-science-of-scaling-agent-systems-when-and-why-agent-systems-work/ Scope: finance, planning, browsing, and workflow benchmarks.
17. Tran, Kiela. "Single-Agent LLMs Outperform Multi-Agent Systems on Multi-Hop Reasoning Under Equal Thinking Token Budgets." arXiv 2604.02460, 2026-04-02. https://arxiv.org/abs/2604.02460
18. Jwalapuram et al. (Salesforce et al.). "The Illusion of Multi-Agent Advantage." arXiv 2606.13003, 2026-06-11. https://arxiv.org/abs/2606.13003
19. Xia et al. "Agentless: Demystifying LLM-based Software Engineering Agents." arXiv 2407.01489, 2024-07-01. https://arxiv.org/abs/2407.01489
20. Huang et al. "AgentCoder." arXiv 2312.13010, 2023-12 (v3 2024-05). https://arxiv.org/abs/2312.13010 Scope: HumanEval + MBPP, 2023 models.
21. Zhang et al. "Rethinking Verification in Agent Harnesses." arXiv 2610.34577, 2026-10-25. https://arxiv.org/abs/2610.34577
22. Song. "When Does a Second Model Help? Cross-Model Review in LLM Verification." arXiv 2610.01471, 2026-10-01. https://arxiv.org/abs/2610.01471
23. Deng et al. "HTN-Orchestrate." arXiv 2610.22195, 2026-10-15. https://arxiv.org/abs/2610.22195 Scope: BrowseComp + science research tasks.
24. Patel et al. "The Bitter Lesson of Tool Calling." arXiv 2608.06370, 2026-08-06. https://arxiv.org/abs/2608.06370
25. Patel et al. "What Happens When the Model Eats the Stack?" arXiv 2609.03141, 2026-09-02. https://arxiv.org/abs/2609.03141
26. Zhao, Zhang, Li. "Can Coding Agents Sustain Continual Evolution without Forgetting?" arXiv 2611.03219, 2026-11-02. https://arxiv.org/abs/2611.03219
27. Chroma (Hong, Troynikov, Huber). "Context Rot." 2025-07-14. https://www.trychroma.com/research/context-rot
28. Panickssery, Bowman, Feng. "LLM Evaluators Recognize and Favor Their Own Generations." arXiv 2404.13076, 2024-04-15. https://arxiv.org/abs/2404.13076
29. Samway et al. "Scaling Inference-Time Compute with Teams of Coding Agents." arXiv 2610.17471, 2026-10-12. https://arxiv.org/abs/2610.17471 Scope: coding-agent teams, bash-only.
30. Huang et al. "Large Language Models Cannot Self-Correct Reasoning Yet." arXiv 2310.01798, ICLR 2024. https://arxiv.org/abs/2310.01798
31. Du et al. "Improving Factuality and Reasoning in Language Models through Multiagent Debate." arXiv 2305.14325, 2023-05-23. https://arxiv.org/abs/2305.14325
32. Choi, Zhu, Li. "Debate or Vote." arXiv 2508.17536, NeurIPS 2025, 2025-08-24. https://arxiv.org/abs/2508.17536
33. Zhang et al. "Stop Overvaluing Multi-Agent Debate." arXiv 2502.08788, 2025-02 (v3 2025-06). https://arxiv.org/abs/2502.08788
34. Brown et al. "Large Language Monkeys." arXiv 2407.21787, 2024-07-31. https://arxiv.org/abs/2407.21787 Scope: 2024 models.
35. Ehrlich et al. "CodeMonkeys." arXiv 2501.14723, 2025-01-24. https://arxiv.org/abs/2501.14723
36. Anthropic. "The advisor strategy: Give agents an intelligence boost." 2026-04-09. https://claude.com/resources/articles/the-advisor-strategy Scope: Haiku 4.5 + Sonnet 4.6 executors, Opus 4.6 advisor.
37. Anthropic. "Advisor tool" (docs). Accessed 2026-12-08. https://platform.claude.com/docs/en/agents-and-tools/tool-use/advisor-tool
38. Chen, Zaharia, Zou. "FrugalGPT." arXiv 2305.05176, 2023-05-09. https://arxiv.org/abs/2305.05176 Scope: 2023 models, question answering.
39. Ong et al. "RouteLLM." arXiv 2406.18665, 2024-06-26. https://arxiv.org/abs/2406.18665 Scope: 2024 models, chat benchmarks.

## Vendor model guides and other sources

40. Anthropic. "Prompting Claude Fable 5.2." V. https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2
41. Anthropic. "Prompting Claude Opus 5.5." V. https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-5
42. Anthropic. "Prompting Claude Sonnet 5.5", and "What's new in Sonnet 5.5." V. https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-sonnet-5-5
43. Anthropic. "Prompting Claude Haiku 5.5." V. https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-haiku-5-5
44. Anthropic. "Effort." V. https://platform.claude.com/docs/en/build-with-claude/effort
45. OpenAI. "A practical guide to building with GPT-6." 2026-10-02. V\*. https://openai.com/index/practical-guide-building-gpt-6/
46. OpenAI. "Rethinking skills and prompts for GPT-6 Astra." V\*. https://developers.openai.com/blog/rethinking-skills-and-prompts-for-gpt-6-astra
47. OpenAI. "Prompt guidance for GPT-5.6." V\*. https://developers.openai.com/api/docs/guides/prompt-guidance-gpt-5p6
48. Google. "What's new in Gemini 4 Carbon", "… Neon", "… Hydrogen", and "Choosing a model." V. https://aistudio.google.com/docs/choosing-a-model
49. Google. "Antigravity models." V. https://antigravity.google/docs/models/
50. OpenAI. "Codex models." V. https://learn.chatgpt.com/docs/models
51. Smékal. "Can your AI agent be cheaper? Investigating the effects of task specifications on token spend in agentic coding tasks." arXiv 2608.25399, 2026-08-26. Concrete acceptance cases matter most at low effort.
52. super-code. "Prompt guidance per vendor, model and effort." Research file docs/prompt-research.md of the super-code repository, 2026-12-08. Reads built-in prompts of Codex + Antigravity from installed CLIs, and items 40-51.

## Gaps in evidence

- [ ] No study tests freehand against heavy harness inside a multi-agent system. Nearest: [29].
- [ ] No study gives the tier where harness stops helping. [1] calls for it. [13] ties it to bash skill.
- [ ] No controlled study of long-lived leads against fresh leads.
- [ ] No evidence for Cursor or Copilot as venue for these models.
- [ ] No study tests brief style inside a vendor harness. [1] swapped whole harness.
- [ ] [1] ran at `high` effort only. Lower-tier result: one benchmark. Not tested: Fable 5.2, Neon, any `small` tier model.
- [ ] No study tests the do-or-delegate rule, or N for best-of-N with frontier agents.
