//! Lookups A and B and the skills that a found skill requires, on index values built by hand:
//! declared terms, aliases, the scope check and its gaps, and entries that claim nothing asked.

use serde_json::{Value, json};

use super::claims::{language_gaps, lookup_a, lookup_b, required_skills};
use super::index::{Index, Kind, Placement, SkillEntry, SkillMetadata};
use super::request::{AskedTerm, FormTerms, Need, RequestForm, TermField, TextQuery};
use super::response::{Found, Gap, Question, Tier};

const LIBRARY: &str = "skills-search";
const LATENCY_NOT_WHEN: &str = "Latency in milliseconds from a database or web call.";

/// One candidate as a trace step shows it: skill name, tier, needs, `why`
/// and questions.
type Step = (String, Tier, Vec<Need>, String, Vec<Question>);

/// The skills of the fixture library `skills-search`, built by hand with the
/// claims their headers hold, in name order.
fn main_index() -> Index {
    let skills = vec![
        entry("fx-coding-rules", Kind::Rule, "coding-standards", |m| {
            m.claims.facts.writes_code = Some(true);
        }),
        entry("fx-debugging", Kind::Method, "testing", |m| {
            m.claims.activity = strings(&["fix"]);
            m.scope.writes_code = vec![true];
            m.not_when = Some("A change that fixes no fault, such as a new feature.".to_owned());
        }),
        entry("fx-design-sketch", Kind::Method, "design", |m| {
            m.claims.activity = strings(&["design"]);
            m.requires = strings(&["fx-validation-plan"]);
        }),
        entry("fx-diagrams", Kind::Tool, "diagrams", |m| {
            m.claims.artefact = strings(&["diagram"]);
            m.replaces = strings(&["fx-old-diagrams"]);
        }),
        entry("fx-gap-ts", Kind::Rule, "coding-standards", |m| {
            m.claims.facts.writes_code = Some(true);
            m.claims.facts.languages = strings(&["ts"]);
        }),
        entry("fx-latency", Kind::Reference, "performance", |m| {
            m.claims.quality = strings(&["latency"]);
            m.claims.touches = strings(&["threads", "allocation"]);
            m.scope.writes_code = vec![true];
            m.scope.languages = strings(&["rust"]);
            m.scope.latency_scale = strings(&["ns_us"]);
            m.not_when = Some(LATENCY_NOT_WHEN.to_owned());
        }),
        entry("fx-old-diagrams", Kind::Tool, "diagrams", |m| {
            m.claims.artefact = strings(&["diagram"]);
        }),
        entry("fx-proptest", Kind::Tool, "testing", |m| {
            m.claims.facts.writes_code = Some(true);
            m.claims.facts.languages = strings(&["rust"]);
            m.claims.facts.repo_dependencies = strings(&["proptest"]);
        }),
        SkillEntry::new("fx-release-notes", LIBRARY),
        entry("fx-test-first", Kind::Method, "testing", |m| {
            m.claims.activity = strings(&["build", "fix"]);
            m.scope.writes_code = vec![true];
            m.not_when = Some("Work that writes no code, such as a change to a README.".to_owned());
        }),
        entry("fx-validation-plan", Kind::Rule, "design", |m| {
            m.claims.artefact = strings(&["plan"]);
            m.placement = Placement::OpenWhen;
        }),
    ];
    Index { skills }
}

/// The form of `value`, with the id `T` when it names none, read against
/// the vocabulary.
fn read(value: Value) -> FormTerms {
    let mut value = value;
    if value.get("id").is_none() {
        value["id"] = json!("T");
    }
    let form: RequestForm = serde_json::from_value(value).expect("the test form is valid");
    FormTerms::read(&form)
}

fn steps(index: &Index, found: &Found) -> Vec<Step> {
    found
        .candidates
        .iter()
        .map(|candidate| {
            (
                index.skills[candidate.skill].name.clone(),
                candidate.tier,
                candidate.needs.clone(),
                candidate.why.clone(),
                candidate.questions.clone(),
            )
        })
        .collect()
}

fn names(index: &Index, found: &Found) -> Vec<String> {
    found
        .candidates
        .iter()
        .map(|candidate| index.skills[candidate.skill].name.clone())
        .collect()
}

fn step(skill: &str, tier: Tier, needs: Vec<Need>, why: &str) -> Step {
    (skill.to_owned(), tier, needs, why.to_owned(), Vec::new())
}

fn entry(
    name: &str,
    kind: Kind,
    category: &str,
    fill: impl FnOnce(&mut SkillMetadata),
) -> SkillEntry {
    let mut metadata = SkillMetadata::new(kind, category);
    fill(&mut metadata);
    let mut entry = SkillEntry::new(name, LIBRARY);
    entry.metadata = Some(metadata);
    entry
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn term(field: TermField, term: &str) -> Need {
    Need::Term {
        field,
        term: term.to_owned(),
    }
}

fn asked(field: TermField, term: &str, from_alias: Option<&str>) -> AskedTerm {
    AskedTerm {
        field,
        term: term.to_owned(),
        from_alias: from_alias.map(str::to_owned),
    }
}

fn scope_question(fact: &str, values: &[&str]) -> Question {
    Question::Scope {
        fact: fact.to_owned(),
        values: strings(values),
    }
}

#[test]
fn unknown_scope_returns_the_skill_with_its_question() {
    let index = main_index();
    let form = read(json!({
        "id": "T3",
        "facts": {"writes_code": true, "languages": ["rust"]},
        "must_have": ["latency"]
    }));

    let b = lookup_b(&index, &form);

    assert_eq!(
        steps(&index, &b),
        [(
            "fx-latency".to_owned(),
            Tier::B,
            vec![term(TermField::Quality, "latency")],
            "declared: quality latency; scope unknown: latency_scale".to_owned(),
            vec![scope_question("latency_scale", &["ns_us"])],
        )]
    );
    assert_eq!(b.gaps, []);
}

#[test]
fn required_skill_comes_with_the_skill_that_requires_it() {
    let index = main_index();
    let form = read(json!({"facts": {"writes_code": true}, "activity": "design"}));

    let b = lookup_b(&index, &form);
    let required = required_skills(&index, &b.candidates);

    assert_eq!(
        steps(&index, &b),
        [step(
            "fx-design-sketch",
            Tier::B,
            vec![term(TermField::Activity, "design")],
            "declared: activity design",
        )]
    );
    assert_eq!(
        steps(&index, &required),
        [step(
            "fx-validation-plan",
            Tier::B,
            vec![Need::Required("fx-design-sketch".to_owned())],
            "required by fx-design-sketch",
        )]
    );
    assert_eq!(required.gaps, []);

    let mut two_requirers = index.clone();
    two_requirers
        .skills
        .push(entry("fx-zrule", Kind::Rule, "design", |m| {
            m.claims.activity = strings(&["design"]);
            m.requires = strings(&["fx-validation-plan"]);
        }));
    let b = lookup_b(&two_requirers, &form);
    let required = required_skills(&two_requirers, &b.candidates);
    assert_eq!(names(&two_requirers, &b), ["fx-design-sketch", "fx-zrule"]);
    assert_eq!(
        steps(&two_requirers, &required),
        [step(
            "fx-validation-plan",
            Tier::B,
            vec![
                Need::Required("fx-design-sketch".to_owned()),
                Need::Required("fx-zrule".to_owned()),
            ],
            "required by fx-design-sketch",
        )]
    );

    let mut missing = index.clone();
    missing
        .skills
        .retain(|entry| entry.name != "fx-validation-plan");
    let b = lookup_b(&missing, &form);
    let required = required_skills(&missing, &b.candidates);
    assert_eq!(steps(&missing, &required), []);
    assert_eq!(
        required.gaps,
        [Gap {
            need: "requires:fx-validation-plan".to_owned(),
            reason: "required by fx-design-sketch, and no served library holds it".to_owned(),
            skill: Some("fx-design-sketch".to_owned()),
            library: None,
            not_when: None,
        }]
    );
}

#[test]
fn unknown_words_are_unrecognised_and_aliases_map_onto_terms() {
    let index = main_index();
    let form = read(json!({
        "must_have": ["p99"],
        "activity": "biuld",
        "touches": ["concurency"],
        "facts": {"frobnicate": 1, "languages": ["cobol"]}
    }));

    let b = lookup_b(&index, &form);

    assert_eq!(
        form.unrecognised,
        [
            "facts:frobnicate",
            "languages:cobol",
            "activity:biuld",
            "touches:concurency"
        ]
    );
    assert_eq!(
        form.terms,
        [asked(TermField::Quality, "latency", Some("p99"))]
    );
    assert_eq!(
        form.keyword_queries,
        [
            TextQuery {
                need: Need::Word("activity:biuld".to_owned()),
                text: "biuld".to_owned(),
            },
            TextQuery {
                need: Need::Word("touches:concurency".to_owned()),
                text: "concurency".to_owned(),
            },
        ]
    );
    assert_eq!(
        steps(&index, &b),
        [(
            "fx-latency".to_owned(),
            Tier::B,
            vec![term(TermField::Quality, "latency")],
            "declared: quality latency (from p99); scope unknown: writes_code, languages, latency_scale"
                .to_owned(),
            vec![
                scope_question("writes_code", &["true"]),
                scope_question("languages", &["rust"]),
                scope_question("latency_scale", &["ns_us"]),
            ],
        )]
    );
    assert!(b.candidates[0].through_alias);
    assert_eq!(b.gaps, []);

    let asked_twice = read(json!({
        "facts": {"writes_code": true, "languages": ["rust"], "latency_scale": "ns_us"},
        "must_have": ["latency", "p99"]
    }));
    let b = lookup_b(&index, &asked_twice);
    assert_eq!(
        asked_twice.terms,
        [asked(TermField::Quality, "latency", None)]
    );
    assert_eq!(
        steps(&index, &b),
        [step(
            "fx-latency",
            Tier::B,
            vec![term(TermField::Quality, "latency")],
            "declared: quality latency; scope met",
        )]
    );
}

#[test]
fn tool_skill_needs_evidence_in_the_repo_or_the_task() {
    let index = main_index();
    let on_dependency = read(json!({
        "facts": {"writes_code": true, "languages": ["rust"], "repo_dependencies": ["proptest"]}
    }));
    let on_task_words = read(json!({
        "facts": {"writes_code": true, "languages": ["rust"]},
        "needs": ["write a property test with proptest"]
    }));
    let on_nothing = read(json!({"facts": {"writes_code": true, "languages": ["rust"]}}));

    let by_dependency = lookup_a(&index, &on_dependency);
    let by_name = lookup_a(&index, &on_task_words);
    let without = lookup_a(&index, &on_nothing);

    let coding_rules = step(
        "fx-coding-rules",
        Tier::A,
        vec![Need::Fact("writes_code".to_owned())],
        "rule: writes_code=true",
    );
    assert_eq!(
        steps(&index, &by_dependency),
        [
            coding_rules.clone(),
            step(
                "fx-proptest",
                Tier::A,
                vec![Need::Fact(
                    "writes_code+languages+repo_dependencies".to_owned()
                )],
                "rule: writes_code=true, languages=rust, repo_dependencies=proptest",
            ),
        ]
    );
    assert_eq!(
        steps(&index, &by_name),
        [
            coding_rules,
            step(
                "fx-proptest",
                Tier::A,
                vec![Need::Fact("writes_code+languages".to_owned())],
                "rule: writes_code=true, languages=rust; tool named in the task: proptest",
            ),
        ]
    );
    assert_eq!(names(&index, &without), ["fx-coding-rules"]);

    let mut metadata = SkillMetadata::new(Kind::Tool, "testing");
    metadata.claims.facts.repo_dependencies = vec!["tokio".to_owned()];
    let mut tokio = SkillEntry::new("fx-tokio", "skills-search");
    tokio.metadata = Some(metadata);
    let only_named = Index {
        skills: vec![tokio],
    };
    let named_in_need = read(json!({"needs": ["build the server on tokio"]}));
    assert_eq!(
        steps(&only_named, &lookup_a(&only_named, &named_in_need)),
        [step(
            "fx-tokio",
            Tier::A,
            vec![Need::Fact("named".to_owned())],
            "rule: tool named in the task: tokio",
        )]
    );
}

const NOISE_ENTRIES: usize = 50;

/// What a lookup found, with each skill named instead of placed, so that two
/// indexes of different sizes can be compared.
type Named = (Vec<(Step, bool)>, Vec<Gap>);

#[derive(Debug, PartialEq)]
struct Lookups {
    a: Named,
    b: Named,
    required: Named,
    language_gaps: Vec<Gap>,
}

/// An entry that claims only terms and facts no test form asks for, while
/// its card and intents repeat every word of those forms.
fn noise(number: usize) -> SkillEntry {
    let mut entry = entry(
        &format!("fx-noise-{number:02}"),
        Kind::Method,
        "testing",
        |m| {
            m.claims.activity = strings(&["review"]);
            m.claims.touches = strings(&["retry"]);
            m.claims.quality = strings(&["readability"]);
            m.claims.artefact = strings(&["brief"]);
            m.claims.facts.role = Some("noise-reviewer".to_owned());
            m.intents = strings(&["latency threads build design rust go writes code proptest"]);
        },
    );
    entry.card = "latency of threads in a rust build, design of go code with proptest".to_owned();
    entry.description = entry.card.clone();
    entry
}

/// The index of the fixture with the noise entries placed among its entries in
/// name order, so every position of a claiming entry moves.
fn noisy_index() -> Index {
    let mut skills = main_index().skills;
    skills.extend((0..NOISE_ENTRIES).map(noise));
    skills.sort_by(|left, right| left.name.cmp(&right.name));
    Index { skills }
}

fn named(index: &Index, found: &Found) -> Named {
    let through_alias = found
        .candidates
        .iter()
        .map(|candidate| candidate.through_alias);
    let candidates = steps(index, found).into_iter().zip(through_alias).collect();
    (candidates, found.gaps.clone())
}

fn lookups(index: &Index, form: &FormTerms) -> Lookups {
    let a = lookup_a(index, form);
    let b = lookup_b(index, form);
    let mut found = a.candidates.clone();
    found.extend(b.candidates.iter().cloned());
    let required = required_skills(index, &found);
    Lookups {
        a: named(index, &a),
        b: named(index, &b),
        required: named(index, &required),
        language_gaps: language_gaps(index, form),
    }
}

#[test]
fn unrelated_entries_change_no_a_or_b_candidate() {
    let forms = [
        read(json!({
            "facts": {"writes_code": true, "languages": ["rust"], "latency_scale": "ns_us"},
            "activity": "build", "touches": ["threads"], "must_have": ["latency"]
        })),
        read(json!({
            "facts": {"writes_code": true, "languages": ["go"], "latency_scale": "ms"},
            "must_have": ["latency"]
        })),
        read(
            json!({"facts": {"writes_code": true, "languages": ["rust"]}, "must_have": ["latency"]}),
        ),
        read(json!({"facts": {"writes_code": true}, "activity": "design"})),
    ];
    let small = main_index();
    let large = noisy_index();
    assert_eq!(large.skills.len(), small.skills.len() + NOISE_ENTRIES);

    for form in &forms {
        let before = lookups(&small, form);
        let after = lookups(&large, form);

        assert!(
            !before.a.0.is_empty() || !before.b.0.is_empty() || !before.b.1.is_empty(),
            "the form must find something, or the test proves nothing: {form:?}"
        );
        assert_eq!(before, after, "form {form:?}");
    }
}
