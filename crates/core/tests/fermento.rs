//! Part 8a at the library's level (core-specification 12: REQ-FER-1, REQ-FER-4, REQ-FER-10, section 4's proposals;
//! formulas 1c and 1e): the parts found once outside fences in each form, the payloads, the proposals' states derived
//! from the record, the answer generated from it, and the skills the tools load from outside the project.

mod common;

use common::*;
use fabrewk_core::Code;
use fabrewk_core::detect::Program;
use fabrewk_core::fermento::{self, Form, MARKER};
use fabrewk_core::record::{Draft, Say, Session, Sign, sha256_hex};
use proptest::prelude::*;
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;

const H: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn block(alias: &str) -> String {
    fermento::block("en", alias)
}

fn split(text: &str) -> Result<fermento::Parts, Code> {
    fermento::split(text, "xel").map_err(|e| e.0)
}

#[test]
fn req_fer_1_the_separator_is_found_once_outside_fences() {
    let input = "# Fermento\n\n1. A point.\n\n";
    let text = format!("{input}{}\n## Answer\n\nText.\n", block("xel"));
    let parts = split(&text).unwrap();
    assert_eq!((parts.input_end, parts.after), (input.len(), input.len() + block("xel").len()));
    assert_eq!(&text[parts.after..], "\n## Answer\n\nText.\n");
    // The catalogue's other rendering is a separator too, and so is a block that ends the file without a break.
    let es = format!("{input}{}", fermento::block("es", "xel"));
    assert!(split(&es).is_ok());
    let bare = format!("{input}{}", block("xel").trim_end());
    assert_eq!(split(&bare).unwrap().after, bare.len());
    // A marker inside a fenced block does not count, whichever fence holds it, and one outside does.
    for fence in ["```", "~~~", "````", "  ```"] {
        let held = format!("{fence}\n{MARKER}\n{}\n", fence.trim());
        assert_eq!(split(&held), Err(Code::SeparatorMissing), "{fence}");
        assert!(split(&format!("{held}{}", block("xel"))).is_ok(), "{fence}");
    }
}

#[test]
fn refusal_separator_missing_ambiguous_and_damaged() {
    let b = block("xel");
    let missing = [
        String::new(),
        "# Fermento\n".into(),
        // Only inside a fence: backticks, tildes, a fence never closed.
        format!("```\n{b}```\n"),
        format!("~~~\n{b}~~~\n"),
        format!("```\n{b}"),
        // A closer shorter than the opener, or of the other mark, does not close.
        format!("````\n{b}```\n"),
        format!("```\n{b}~~~\n"),
        // The marker indented, or with anything else on its line.
        format!(" {MARKER}\n"),
        format!("{MARKER} \n"),
        format!("{}\n", MARKER.replace("v1", "v2")),
    ];
    for text in &missing {
        assert_eq!(split(text), Err(Code::SeparatorMissing), "{text:?}");
    }
    // A fence indented four spaces is code, not a fence; an info string of a backtick fence holds no backtick.
    assert!(split(&format!("    ```\n{b}")).is_ok());
    assert!(split(&format!("```a`b\n{b}")).is_ok());
    // Two markers outside fences, even when one stands in the answer zone.
    assert_eq!(split(&format!("{b}{b}")), Err(Code::SeparatorAmbiguous));
    assert_eq!(split(&format!("{b}\nAnswer\n{MARKER}\n")), Err(Code::SeparatorAmbiguous));
    // A banner line edited, taken away or added, the marker alone, a block of another alias.
    let damaged = [
        b.replace("INPUT", "input"),
        b.lines().filter(|l| !l.starts_with("## The")).collect::<Vec<_>>().join("\n") + "\n",
        format!("{b}#\n").replace("####\n#", "####\n"),
        format!("{MARKER}\n"),
        block("ana"),
        format!("x\n{}", b.replacen("\n#", "\n\n#", 1)),
    ];
    for text in &damaged[..5] {
        assert_eq!(split(text), Err(Code::SeparatorDamaged), "{text:?}");
    }
    assert_eq!(split(&damaged[5]), Err(Code::SeparatorDamaged));
}

/// A reference written from CommonMark's rules for fenced code blocks, apart from the finder: whether each line lies
/// outside every fence.
fn outside(lines: &[String]) -> Vec<bool> {
    let mut open: Option<(u8, usize)> = None;
    let mut out = Vec::new();
    for line in lines {
        let b = line.as_bytes();
        let indent = b.iter().take_while(|c| **c == b' ').count();
        let rest = &b[indent..];
        let mark = rest.first().copied().filter(|c| *c == b'`' || *c == b'~');
        let run = mark.map_or(0, |m| rest.iter().take_while(|c| **c == m).count());
        let fence = (indent < 4 && run >= 3).then(|| (mark.unwrap(), run, &rest[run..]));
        match (open, fence) {
            (None, Some((m, n, tail))) if m == b'~' || !tail.contains(&b'`') => {
                open = Some((m, n));
                out.push(false);
            }
            (None, _) => out.push(true),
            (Some((m, n)), Some((c, k, tail)))
                if c == m && k >= n && tail.iter().all(|c| *c == b' ' || *c == b'\t') =>
            {
                open = None;
                out.push(false);
            }
            (Some(_), _) => out.push(false),
        }
    }
    out
}

const LINES: &[&str] = &[
    "```",
    "````",
    "~~~",
    "~~~~",
    "  ```",
    "   ~~~",
    "    ```",
    "``` rust",
    "```a`b",
    "~~~ a`b",
    "``` ",
    "```x",
    "text",
    "",
    "1. point",
    "# heading",
    MARKER,
    " <!-- fabrewk:fermento-separator v1 -->",
    "<!-- fabrewk:fermento-separator v2 -->",
];

proptest! {
    #[test]
    fn req_fer_1_the_finder_agrees_with_a_reference_fence_scanner(
        lines in proptest::collection::vec(proptest::sample::select(LINES), 0..24),
        end in any::<bool>(),
    ) {
        let owned: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        let text = owned.join("\n") + if end && !owned.is_empty() { "\n" } else { "" };
        let marks = owned.iter().zip(outside(&owned)).filter(|(l, out)| *out && l.as_str() == MARKER).count();
        // No block stands around the marker, so a single marker is a damaged separator, never a found one.
        let want = match marks {
            0 => Code::SeparatorMissing,
            1 => Code::SeparatorDamaged,
            _ => Code::SeparatorAmbiguous,
        };
        prop_assert_eq!(split(&text), Err(want), "{:?}", text);
    }
}

const PLAIN: &[&str] = &[
    "```",
    "````",
    "~~~",
    "~~~~",
    "  ```",
    "   ~~~",
    "    ```",
    "``` rust",
    "```a`b",
    "~~~ a`b",
    "text",
    "",
    "1. point",
    "# heading",
    "> quoted",
    "- item",
];

proptest! {
    #[test]
    fn req_fer_1_a_separator_after_any_input_is_found_where_the_reference_says(
        input in proptest::collection::vec(proptest::sample::select(PLAIN), 0..16),
        answer in proptest::collection::vec(proptest::sample::select(PLAIN), 0..8),
    ) {
        let lines: Vec<String> = input.iter().map(|l| l.to_string()).collect();
        let head: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let tail: String = answer.iter().map(|l| format!("\n{l}")).collect();
        let text = format!("{head}{}{tail}", block("xel"));
        let all: Vec<String> = text.lines().map(str::to_owned).collect();
        let found = split(&text);
        if outside(&all)[lines.len()] {
            let parts = found.unwrap();
            prop_assert_eq!((parts.input_end, parts.after), (head.len(), head.len() + block("xel").len()));
        } else {
            prop_assert_eq!(found, Err(Code::SeparatorMissing));
        }
    }
}

/// The fermento of formula 1e, and of 1c until a sweep converts it: `text` with the lines of 1c as the form writes them.
fn in_form(text: &str, form: Form) -> String {
    match form {
        Form::Headings => text
            .replace("MAESTRO:", "## Maestro [input]")
            .replace("AGENTE:", "## Agente [output]")
            .replace("AGENT:", "## Agent [output]"),
        _ => text.to_owned(),
    }
}

#[test]
fn formula_1e_1_the_maintainers_part_is_under_its_heading_and_the_agents_under_the_agents() {
    for form in [Form::Headings, Form::Lines] {
        let f = |text: &str| in_form(text, form);
        let header = f("# Fermento\n\n1. Not an idea: above MAESTRO:.\n\nWrite under `MAESTRO:`.\n\n");
        let input = f("\nAn idea, unnumbered.\n\n```\nMAESTRO:\nAGENTE:\n```\n\n");
        for agent in ["AGENT:", "AGENTE:"] {
            let text = format!("{header}{}\n{input}{}\n\n## Answer\n", f("MAESTRO:"), f(agent));
            let parts = split(&text).unwrap();
            assert_eq!((parts.form, parts.head), (form, header.len()));
            assert_eq!(parts.input(&text), input);
            assert_eq!(&text[..parts.input_end], format!("{header}{}\n{input}", f("MAESTRO:")));
            assert_eq!(&text[parts.after..], "\n## Answer\n");
        }
        // Lines broken by CRLF, and an agent's line that ends the file without a break.
        let bare = f("MAESTRO:\r\n1. x\r\nAGENTE:");
        let parts = split(&bare).unwrap();
        assert_eq!((parts.input(&bare), parts.after), ("1. x\r\n", bare.len()));
        let b = block("xel");
        let missing = [
            f("MAESTRO:\n"),
            f("AGENTE:\n"),
            // Only inside a fence, or in a fence never closed; indented, with anything else on its line, or not as the
            // catalogue writes it.
            f("```\nMAESTRO:\n```\nAGENTE:\n"),
            f("MAESTRO:\n```\nAGENTE:\n"),
            f(" MAESTRO:\nAGENTE:\n"),
            f("MAESTRO: \nAGENTE:\n"),
            f("MAESTRO:\n> AGENTE:\n"),
            f("MAESTRO :\nAGENTE :\n"),
        ];
        for text in &missing {
            assert_eq!(split(text), Err(Code::SeparatorMissing), "{text:?}");
        }
        let ambiguous = [
            f("MAESTRO:\nMAESTRO:\nAGENTE:\n"),
            f("MAESTRO:\nAGENTE:\nAGENTE:\n"),
            // Two renderings of the agent's opener are two agent's openers.
            f("MAESTRO:\nAGENT:\nAGENTE:\n"),
            // F1E-8: an opener of the form with the old separator, or the marker in the form's input.
            format!("{}\n{b}", f("MAESTRO:")),
            format!("{b}\n{}\n", f("AGENTE:")),
            f(&format!("MAESTRO:\n{MARKER}\nAGENTE:\n")),
        ];
        for text in &ambiguous {
            assert_eq!(split(text), Err(Code::SeparatorAmbiguous), "{text:?}");
        }
        assert_eq!(split(&f("AGENTE:\nMAESTRO:\n")), Err(Code::SeparatorDamaged));
        assert_eq!(split(&f("AGENTE:\nx\nMAESTRO:\n1. y\n")), Err(Code::SeparatorDamaged));
    }
    // F1E-8: the openers of two forms are ambiguous, whichever stands in the other's part, so that no conversion
    // shortens a maintainer's part; inside a fence they are an example.
    for both in [
        "## Maestro [input]\nMAESTRO:\nAGENT:\n## Agent [output]\n",
        "MAESTRO:\nBefore.\n## Maestro [input]\nExample.\n## Agent [output]\nKEEP THIS\nAGENTE:\n",
        "## Maestro [input]\nAGENT:\n",
    ] {
        assert_eq!(split(both), Err(Code::SeparatorAmbiguous), "{both:?}");
    }
    let old = format!("Before.\n## Maestro [input]\nExample.\n## Agent [output]\nKEEP THIS\n{}", block("xel"));
    assert_eq!(split(&old), Err(Code::SeparatorAmbiguous));
    let example = "MAESTRO:\n```\n## Maestro [input]\n## Agent [output]\n```\nAGENTE:\n";
    assert_eq!(split(example).unwrap().form, Form::Lines);
    assert_eq!(split("Maestro:\nagente:\n## maestro [input]\n"), Err(Code::SeparatorMissing));
    // A new fermento: the header, then an empty part, under the headings of the maintainer's language.
    let new = fermento::empty("es", "# Fermento de xel\n\n");
    assert_eq!(new, "# Fermento de xel\n\n## Maestro [input]\n\n## Agente [output]\n");
    assert_eq!(fermento::empty("en", ""), "## Maestro [input]\n\n## Agent [output]\n");
    let parts = split(&new).unwrap();
    assert!(parts.form == Form::Headings && parts.input(&new) == "\n");
    // The old separator is found as before, its maintainer's part from the file's start.
    let old = format!("# F\n\n1. One.\n\n{}", block("xel"));
    let parts = split(&old).unwrap();
    assert!(parts.form == Form::Marker && parts.input_start == 0 && parts.input(&old) == "# F\n\n1. One.\n\n");
}

#[test]
fn formula_1e_1_composed_converts_each_old_form_once_keeping_the_maintainers_part_or_gives_nothing() {
    // F1C-4: what a sweep writes is composed and split before anything is written.
    let input = "# F\n\n1. One.\n\nAnother, unnumbered.\n\n";
    let forms = [
        (format!("{input}{}", block("xel")), String::new()),
        (format!("Head\n\nMAESTRO:\n{input}AGENT:\n\n## Old\n"), "Head\n\n".to_owned()),
        (format!("Head\n\n## Maestro [input]\n{input}## Agent [output]\n\n## Old\n"), "Head\n\n".to_owned()),
    ];
    for (text, head) in forms {
        let parts = split(&text).unwrap();
        let out = fermento::composed(&text, &parts, "xel", "es", "## Answer\n").unwrap();
        let again = split(&out).unwrap();
        assert!(again.form == Form::Headings && again.input(&out) == input && out.ends_with("\n## Answer\n"), "{out}");
        // The conversion puts the maintainer's language's headings in place of the old openers, the rest as it was;
        // a fermento of 1e keeps its own.
        let agent = if parts.form == Form::Headings { "## Agent [output]" } else { "## Agente [output]" };
        assert_eq!(out, format!("{head}## Maestro [input]\n{input}{agent}\n\n## Answer\n"));
        // An answer that would open a part, or leave the agent's heading inside a fence it opens before it, gives none.
        for answer in ["x\n## Agente [output]\n", "x\n## Maestro [input]\n", "```\nopen\n"] {
            let composed = fermento::composed(&text, &parts, "xel", "es", answer);
            assert_eq!(composed.is_none(), answer != "```\nopen\n", "{answer:?}");
        }
    }
}

const PARTS: &[&str] = &[
    "```",
    "~~~",
    "    ```",
    "```a`b",
    "text",
    "",
    "1. point",
    "## Maestro [input]",
    "## Agent [output]",
    "## Agente [output]",
    "## maestro [input]",
    " ## Agent [output]",
    "MAESTRO:",
    "AGENT:",
    "AGENTE:",
    " MAESTRO:",
    "AGENTE: ",
    "maestro:",
    "> AGENT:",
    MARKER,
];

proptest! {
    #[test]
    fn formula_1e_the_parts_are_found_where_a_reference_says(
        lines in proptest::collection::vec(proptest::sample::select(PARTS), 0..20),
        end in any::<bool>(),
    ) {
        let owned: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        let text = owned.join("\n") + if end && !owned.is_empty() { "\n" } else { "" };
        let out = outside(&owned);
        let at = |set: &[&str]| -> Vec<usize> {
            (0..owned.len()).filter(|&i| out[i] && set.contains(&owned[i].as_str())).collect()
        };
        let headings = (at(&["## Maestro [input]"]), at(&["## Agent [output]", "## Agente [output]"]), Form::Headings);
        let lines = (at(&["MAESTRO:"]), at(&["AGENT:", "AGENTE:"]), Form::Lines);
        let k = at(&[MARKER]);
        // Where each line starts, in bytes: the parts are cut there.
        let start = |i: usize| owned[..i].iter().map(|l| l.len() + 1).sum::<usize>().min(text.len());
        let got = split(&text);
        // The first form whose opener stands is the form read; with none, the marker, which no block stands around
        // here, so that alone it is damaged, never found.
        let stand = [&headings, &lines].iter().filter(|(m, a, _)| !m.is_empty() || !a.is_empty()).count();
        let read = [headings, lines].into_iter().find(|(m, a, _)| !m.is_empty() || !a.is_empty());
        match read {
            // F1E-8: the openers of two forms are ambiguous.
            _ if stand + usize::from(!k.is_empty()) > 1 => prop_assert_eq!(got, Err(Code::SeparatorAmbiguous)),
            None => prop_assert_eq!(got, Err(match k.len() { 0 => Code::SeparatorMissing, 1 => Code::SeparatorDamaged, _ => Code::SeparatorAmbiguous })),
            Some((m, a, form)) => match (&m[..], &a[..]) {
                ([], _) | (_, []) => prop_assert_eq!(got, Err(Code::SeparatorMissing)),
                ([m], [a]) if m < a => {
                    let parts = got.unwrap();
                    prop_assert_eq!((parts.head, parts.input_start, parts.input_end, parts.after), (start(*m), start(m + 1), start(*a), start(a + 1)));
                    prop_assert_eq!(parts.form, form);
                }
                ([_], [_]) => prop_assert_eq!(got, Err(Code::SeparatorDamaged)),
                _ => prop_assert_eq!(got, Err(Code::SeparatorAmbiguous)),
            },
        }
    }
}

fn agent(kind: &str, payload: Value) -> Draft {
    let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": "m", "modelObserved": null});
    Draft { kind: kind.into(), actor, policy: H.into(), instance: "i".into(), say: None, payload }
}

fn person(kind: &str, payload: Value) -> Draft {
    let actor = json!({"kind": "person", "alias": "xel", "role": "maestro"});
    let say = Some(Say { text: "Lo decido.".into(), lang: "es-MX".into() });
    Draft { kind: kind.into(), actor, policy: H.into(), instance: "i".into(), say, payload }
}

/// A numbered point a sweep answered before formula 1e.
fn recommendation(n: u32, text: &str) -> Value {
    let rec = json!({"point": format!("About {n}"), "clarify": "Say it in one line.", "destination": "alambique 6.1"});
    json!({"number": n, "digest": sha256_hex(text.as_bytes()), "recommendation": rec})
}

/// A sweep as Fabrewk recorded it before formula 1e.
fn sweep(points: Vec<Value>, skills: Value) -> Draft {
    agent("sweep-recorded", json!({"input": H, "points": points, "heads": {}, "skills": skills}))
}

/// A proposal tied to a numbered point, as recorded before formula 1e.
fn proposal(id: &str, n: u32, text: &str, unit_text: &str) -> Draft {
    let unit = json!({"kind": "point", "n": 6, "m": 1, "text": unit_text});
    let key = json!({"point": "6.1", "key": "[decidido]"});
    agent(
        "proposal-recorded",
        json!({"id": id, "point": {"number": n, "digest": sha256_hex(text.as_bytes())}, "target": "alambique",
               "base": H, "units": [unit], "keys": [key], "result": H}),
    )
}

/// An idea a sweep answers (formula 1e point 3): the digest of the maintainer's text, and a recommendation titled
/// `title`.
fn idea(text: &str, title: &str) -> Value {
    let rec = json!({"point": title, "clarify": "Say it in one line.", "destination": "alambique 6.1"});
    json!({"idea": sha256_hex(text.as_bytes()), "recommendation": rec})
}

fn swept(ideas: Vec<Value>) -> Draft {
    agent("sweep-recorded", json!({"input": H, "ideas": ideas, "heads": {}}))
}

/// A proposal tied to the idea whose text is `text` (formula 1e point 3).
fn proposal_for(id: &str, text: &str, unit_text: &str) -> Draft {
    let unit = json!({"kind": "point", "n": 6, "m": 1, "text": unit_text});
    let key = json!({"point": "6.1", "key": "[decidido]"});
    agent(
        "proposal-recorded",
        json!({"id": id, "idea": sha256_hex(text.as_bytes()), "target": "alambique", "base": H, "units": [unit],
               "keys": [key], "result": H}),
    )
}

/// Appends `drafts` to a stream and finishes; `person` drafts are signed.
fn write(f: &Fixture, stream: &str, drafts: &[Draft]) {
    let mut s = Session::begin(&f.domain, None, &f.verifier()).unwrap();
    let mut head = s.head(stream).unwrap();
    for d in drafts {
        let signer = d.say.is_some().then(|| f.signer());
        head = Some(s.append(stream, head.as_ref(), d, signer.as_ref().map(|s| s as &dyn Sign)).unwrap());
    }
    s.finish(&f.verifier(), &[]).unwrap();
}

#[test]
fn req_fer_4_the_answer_is_generated_from_the_events_in_the_maintainers_language() {
    let f = Fixture::new("answer", false);
    let (one, two) = ("An idea with no number.", "2. A numbered one.");
    write(
        &f,
        "fermento-xel",
        &[
            swept(vec![idea(two, "The second, first"), idea(one, "The first")]),
            proposal_for("p-1234abcd", one, "**6.1.** New text with ``` inside."),
        ],
    );
    let record = f.replay();
    let en = fermento::answer(&record, "xel", "en");
    // Formula 1e points 3 and 5: the ideas in the order the integrator answered them, numbered by that order, and
    // nothing above them; no heading of its own, since the Agent heading opens the part.
    assert!(
        en.starts_with("**1. The second, first**\n\nSay it in one line.\n\nDestination: alambique 6.1\n\n"),
        "{en}"
    );
    assert!(en.contains("**2. The first**"));
    // Formula 1c point 4: the proposal in prose, titled by the idea it answers, what it changes and then what
    // approving it does, with the two short commands that decide it and no flag; its identifier only in them. The
    // drafted text is fenced by a fence longer than any backticks it holds.
    let proposal = &en[en.find("### Proposals for a maestro").unwrap()..];
    assert!(
        proposal.contains(
            "**A proposal for the alambique, about: The first**\n\nWhat it changes:\n\n\
             Point 6.1, replaced whole:\n\n````\n**6.1.** New text with ``` inside.\n````\n\n\
             The status key of point 6.1 becomes [decidido].\n\n\
             Approving it puts this text in the alambique in place of what it replaces, and records the maestro's \
             decision with their words and signature. To approve it, a maestro runs the first of these commands; to \
             discard it, the second. Each asks for their words.\n\n    fabrewk approve p-1234abcd\n    \
             fabrewk discard p-1234abcd\n\n"
        ),
        "{proposal}"
    );
    // PD-32 and 1c: no command carries a flag or words to copy; formula 1e point 5: no skill of the machine.
    assert!(!proposal.contains(" --") && !proposal.contains("<your words>"), "{proposal}");
    assert!(!en.contains("Skills") && en.ends_with("fabrewk discard p-1234abcd\n\n"), "{en}");
    assert_eq!(en.matches("p-1234abcd").count(), 2);
    // The same record gives the same text, and Spanish for a Spanish catalogue; a tag with no catalogue falls to `en`.
    assert_eq!(en, fermento::answer(&record, "xel", "en"));
    let es = fermento::answer(&record, "xel", "es");
    assert!(es.starts_with("**1. The second, first**\n\nSay it in one line.\n\nDestino: alambique 6.1\n\n"), "{es}");
    assert!(
        es.contains(
            "**Una propuesta para el alambique, sobre: The first**\n\nLo que cambia:\n\nEl punto 6.1, reemplazado completo:"
        ) && es.contains(
            "Aprobarla pone este texto en el alambique en lugar de lo que reemplaza, y registra la decisión del \
             maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para \
             descartarla, el segundo. Cada uno le pide sus palabras.\n\n    fabrewk approve p-1234abcd\n"
        ),
        "{es}"
    );
    // No generated line is the old separator's marker or opens a part in any form, so the next sweep splits as before.
    let opens = |l: &str| {
        l == MARKER
            || ["MAESTRO:", "AGENT:", "AGENTE:", "## Maestro [input]", "## Agent [output]", "## Agente [output]"]
                .contains(&l)
    };
    assert!(!en.lines().any(opens) && !es.lines().any(opens));
    // Another maintainer's fermento has nothing to show.
    assert_eq!(
        fermento::answer(&record, "ana", "en"),
        "No current recommendations: there are no ideas to answer, and nothing waits for a maestro.\n"
    );
}

#[test]
fn formula_1e_4_a_proposal_waits_for_a_maestro_after_its_idea_is_gone() {
    let f = Fixture::new("stale", false);
    let (one, two) = ("First idea.", "Second idea.");
    write(
        &f,
        "fermento-xel",
        &[
            swept(vec![idea(one, "The first"), idea(two, "The second")]),
            proposal_for("p-aaaaaaaa", two, "**6.1.** A."),
            proposal_for("p-bbbbbbbb", one, "**6.1.** B."),
        ],
    );
    // A later sweep answered only the first idea: the maintainer cleared the second, or changed it. Both proposals
    // still wait, each titled by its idea as the sweep that answered it gave it, and both can be approved.
    write(&f, "fermento-xel", &[swept(vec![idea(one, "The first, again")])]);
    let en = fermento::answer(&f.replay(), "xel", "en");
    assert!(en.contains("**A proposal for the alambique, about: The second**\n\nWhat it changes:"), "{en}");
    assert!(en.contains("**A proposal for the alambique, about: The first, again**\n\nWhat it changes:"), "{en}");
    assert!(en.contains("fabrewk approve p-aaaaaaaa") && en.contains("fabrewk approve p-bbbbbbbb"), "{en}");
    // Withdrawn by an answer, or discarded, a proposal leaves the answer; the order is by identifier.
    let withdrawn = json!({"id": "p-aaaaaaaa", "why": "answer"});
    write(&f, "fermento-xel", &[Draft { actor: json!({"kind": "fabrewk"}), ..agent("proposal-withdrawn", withdrawn) }]);
    let record = f.replay();
    let en = fermento::answer(&record, "xel", "en");
    assert!(!en.contains("p-aaaaaaaa") && en.contains("p-bbbbbbbb"), "{en}");
    let all = fermento::proposals(&record).unwrap();
    assert_eq!((all["p-aaaaaaaa"].state, all["p-bbbbbbbb"].state), ("withdrawn", "pending"));
}

#[test]
fn formula_1e_3_a_proposal_recorded_before_1e_is_titled_by_its_numbered_point() {
    let f = Fixture::new("before-1e", false);
    let two = "2. Second point.";
    write(
        &f,
        "fermento-xel",
        &[sweep(vec![recommendation(2, two)], json!([])), proposal("p-aaaaaaaa", 2, two, "**6.1.** A.")],
    );
    // The record of before 1e replays as it was; its proposal waits under the title its point was given, with the
    // ideas of a sweep of 1e above it.
    write(&f, "fermento-xel", &[swept(vec![idea("New.", "A new idea")])]);
    let en = fermento::answer(&f.replay(), "xel", "en");
    assert!(en.starts_with("**1. A new idea**"), "{en}");
    assert!(
        en.contains("**A proposal for the alambique, about: About 2**") && en.contains("fabrewk approve p-aaaaaaaa")
    );
}

/// F1F-16: a proposal is tied to one of a numbered point, an idea or the words asked in the chat, never to two.
#[test]
fn f1f_16_a_proposal_is_tied_to_exactly_one_of_point_idea_and_words_asked() {
    let base = json!({"id": "p-aaaaaaaa", "target": "rules", "base": H, "keys": [], "result": H,
                      "units": [{"kind": "rule", "n": 1, "text": "One."}]});
    let point = json!({"number": 1, "digest": H});
    let asked = json!({"text": "Agrega la regla.", "lang": "es-MX"});
    let ties = [("point", point), ("idea", json!(H)), ("asked", asked)];
    for n in 0..8u32 {
        let mut p = base.clone();
        for (i, (k, v)) in ties.iter().enumerate() {
            if n & (1 << i) != 0 {
                p[*k] = v.clone();
            }
        }
        let alone = n.count_ones() == 1;
        assert_eq!(fermento::check("proposal-recorded", &p).is_ok(), alone, "{p}");
    }
}

/// F1F-8: an idea's proposals of before 1e count, by the digest of their point's text: one pending keeps it from being
/// one to delete, and one discarded makes it one.
#[test]
fn f1f_8_a_proposal_tied_to_a_numbered_point_counts_for_its_idea_s_delete_notice() {
    let text = "1. Retain this example.";
    let delete = fermento::answer;
    for (name, decided) in [("legacy-pending", false), ("legacy-discarded", true)] {
        let f = Fixture::new(name, false);
        write(
            &f,
            "fermento-xel",
            &[sweep(vec![recommendation(1, text)], json!([])), proposal("p-aaaaaaaa", 1, text, "**6.1.** A.")],
        );
        let mut drafts = vec![
            proposal_for("p-bbbbbbbb", text, "**6.1.** B."),
            person("proposal-discarded", json!({"id": "p-bbbbbbbb"})),
        ];
        if decided {
            drafts.push(person("proposal-discarded", json!({"id": "p-aaaaaaaa"})));
        }
        drafts.push(swept(vec![idea(text, "The example")]));
        write(&f, "fermento-xel", &drafts);
        let en = delete(&f.replay(), "xel", "en");
        let notice = fabrewk_core::cli::say("en", "fermento.delete", &[]);
        assert_eq!(en.contains(&notice), decided, "{name}: {en}");
    }
}

#[test]
fn req_reg_6_proposals_are_held_to_the_table_on_replay() {
    let two = "2. Second point.";
    let base = || vec![sweep(vec![recommendation(2, two)], json!([])), proposal("p-aaaaaaaa", 2, two, "**6.1.** A.")];
    let broken = |name: &str, more: Vec<Draft>, stream: &str| {
        let f = Fixture::new(name, false);
        write(&f, "fermento-xel", &base());
        let mut s = Session::begin(&f.domain, None, &f.verifier()).unwrap();
        let mut head = s.head(stream).unwrap();
        for d in &more {
            let signer = d.say.is_some().then(|| f.signer());
            head = Some(s.append(stream, head.as_ref(), d, signer.as_ref().map(|s| s as &dyn Sign)).unwrap());
        }
        s.finish(&f.verifier(), &[]).unwrap_err_or_replay_error(&f)
    };
    // Recorded twice; decided twice; withdrawn after a discard; unknown; another maintainer's; incorporated after a
    // discard.
    let fabrewk = |d: Draft| Draft { actor: json!({"kind": "fabrewk"}), say: None, ..d };
    let cases: Vec<(&str, Vec<Draft>, &str)> = vec![
        ("duplicate", vec![sweep(vec![recommendation(2, two), recommendation(2, two)], json!([]))], "fermento-xel"),
        ("duplicate-idea", vec![swept(vec![idea(two, "a"), idea(two, "b")])], "fermento-xel"),
        (
            "untied",
            vec![agent(
                "proposal-recorded",
                json!({"id": "p-bbbbbbbb", "target": "alambique", "base": H, "result": H, "keys": [],
                       "units": [{"kind": "point", "n": 6, "m": 1, "text": "x"}]}),
            )],
            "fermento-xel",
        ),
        (
            "withdrawn-elsewhere",
            vec![fabrewk(agent("proposal-withdrawn", json!({"id": "p-aaaaaaaa", "why": "point-gone"})))],
            "fermento-ana",
        ),
        ("twice", vec![proposal("p-aaaaaaaa", 2, two, "**6.1.** A.")], "fermento-xel"),
        ("unknown", vec![person("proposal-discarded", json!({"id": "p-cccccccc"}))], "fermento-xel"),
        ("elsewhere", vec![person("proposal-discarded", json!({"id": "p-aaaaaaaa"}))], "fermento-ana"),
        (
            "after-discard",
            vec![
                person("proposal-discarded", json!({"id": "p-aaaaaaaa"})),
                Draft {
                    actor: json!({"kind": "fabrewk"}),
                    say: None,
                    ..agent("proposal-withdrawn", json!({"id": "p-aaaaaaaa", "why": "point-gone"}))
                },
            ],
            "fermento-xel",
        ),
    ];
    for (name, more, stream) in cases {
        assert_eq!(broken(name, more, stream), Code::RecordTransitionInvalid, "{name}");
    }
}

trait ReplayError {
    fn unwrap_err_or_replay_error(self, f: &Fixture) -> Code;
}

impl<T: std::fmt::Debug> ReplayError for Result<T, fabrewk_core::Error> {
    fn unwrap_err_or_replay_error(self, f: &Fixture) -> Code {
        // `finish` replays the whole record before it commits, so a record the table refuses fails there.
        match self {
            Err(e) => e.code().unwrap(),
            Ok(_) => fabrewk_core::record::replay(&f.domain, &f.verifier()).unwrap_err()[0].code().unwrap(),
        }
    }
}

#[test]
fn refusal_answer_invalid_and_the_payloads_of_the_kinds() {
    let answer = |edit: Value| {
        json!({"agent": {"tool": "t", "provider": "p", "model": "m"},
               "ideas": [{"idea": "An idea.", "recommendation": {"point": "a", "clarify": "b", "destination": "c"}, "edit": edit}]})
    };
    let good = json!({"target": "alambique", "base": H, "keys": [], "result": H,
                      "units": [{"kind": "section", "n": 6, "text": "## 6. New\n"}]});
    fermento::check_answer(&answer(good.clone())).unwrap();
    let with = |f: &dyn Fn(&mut Value)| {
        let mut e = good.clone();
        f(&mut e);
        fermento::check_answer(&answer(e)).unwrap_err().code()
    };
    let invalid = Some(Code::AnswerInvalid);
    assert_eq!(with(&|e| e["units"] = json!([])), invalid);
    // A unit its target does not take, one with the numbers its kind does not need, a text that is blank or null.
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "rule", "n": 1, "text": "R1."}])), invalid);
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "opening", "n": 1, "text": "x"}])), invalid);
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "point", "n": 6, "text": "x"}])), invalid);
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "section", "n": 6, "m": 1, "text": "x"}])), invalid);
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "section", "n": 6, "text": null}])), invalid);
    assert_eq!(with(&|e| e["units"] = json!([{"kind": "section", "n": 6, "text": " "}])), invalid);
    let twice = json!({"kind": "section", "n": 6, "text": "x"});
    assert_eq!(with(&|e| e["units"] = json!([twice, twice])), invalid);
    // A rules edit holds rules only, and a rule may be removed with `null`.
    let rules = |units: Value| {
        fermento::check_answer(&answer(json!({"target": "rules", "base": H, "keys": [], "result": H, "units": units})))
    };
    rules(json!([{"kind": "rule", "n": 4, "text": null}, {"kind": "rule", "n": 5, "text": "R5. Be brief."}])).unwrap();
    assert_eq!(rules(json!([{"kind": "section", "n": 4, "text": "x"}])).unwrap_err().code(), invalid);
    // A target no edit has, a field of the wrong type or an unknown one; a repeated number, the marker as a line.
    assert_eq!(with(&|e| e["target"] = json!("elsewhere")), invalid);
    assert_eq!(with(&|e| e["extra"] = json!(1)), invalid);
    assert_eq!(with(&|e| e["keys"] = json!("none")), invalid);
    // In a recorded payload the same shape is the record's own failure, which the version check names.
    let recorded = json!({"id": "p-aaaaaaaa", "point": {"number": 1, "digest": H}, "target": "alambique", "base": H,
                          "units": [], "keys": [], "result": H, "extra": 1});
    assert_eq!(fermento::check("proposal-recorded", &recorded).unwrap_err().code(), Some(Code::RecordVersionUnknown));
    // Each kind of a fermento holds its shape and its content in the record; a sweep names a point once.
    let rec = |n: u32| json!({"number": n, "digest": H, "recommendation": {"point": "a", "clarify": "b", "destination": "c"}});
    let sweep_of = |points: Value| json!({"input": H, "points": points, "heads": {}, "skills": []});
    assert_eq!(
        fermento::check("sweep-recorded", &json!({"input": 1})).unwrap_err().code(),
        Some(Code::RecordVersionUnknown)
    );
    assert_eq!(fermento::check("sweep-recorded", &sweep_of(json!([rec(1), rec(1)]))).unwrap_err().code(), invalid);
    fermento::check("sweep-recorded", &sweep_of(json!([rec(1), rec(2)]))).unwrap();
    for (kind, bad) in [("proposal-withdrawn", json!({"id": "p-aaaaaaaa"})), ("proposal-discarded", json!({"id": 5}))] {
        assert_eq!(fermento::check(kind, &bad).unwrap_err().code(), Some(Code::RecordVersionUnknown), "{kind}");
    }
    let empty = json!({"id": "p-aaaaaaaa", "point": {"number": 1, "digest": H}, "target": "alambique", "base": H,
                       "units": [], "keys": [], "result": H});
    assert_eq!(fermento::check("proposal-recorded", &empty).unwrap_err().code(), invalid);
    // Formula 1e: the ideas of a sweep as recorded, each its digest once; the withdrawals an answer names.
    let ideas_of = |ideas: Value| json!({"input": H, "ideas": ideas, "heads": {}});
    fermento::check("sweep-recorded", &ideas_of(json!([idea("a", "a"), idea("b", "a")]))).unwrap();
    assert_eq!(
        fermento::check("sweep-recorded", &ideas_of(json!([idea("a", "a"), idea("a", "b")]))).unwrap_err().code(),
        invalid
    );
    let tied = json!({"id": "p-aaaaaaaa", "idea": H, "target": "alambique", "base": H, "keys": [], "result": H,
                      "units": [{"kind": "section", "n": 6, "text": "x"}]});
    fermento::check("proposal-recorded", &tied).unwrap();
    // F1E-4: a proposal tied to neither a point nor an idea, or to both; a sweep of neither points nor ideas, or both.
    let mut untied = tied.clone();
    untied.as_object_mut().unwrap().remove("idea");
    assert_eq!(fermento::check("proposal-recorded", &untied).unwrap_err().code(), invalid);
    let mut both = tied.clone();
    both["point"] = json!({"number": 1, "digest": H});
    assert_eq!(fermento::check("proposal-recorded", &both).unwrap_err().code(), invalid);
    assert_eq!(fermento::check("sweep-recorded", &json!({"input": H, "heads": {}})).unwrap_err().code(), invalid);
    let both = json!({"input": H, "heads": {}, "points": [], "ideas": []});
    assert_eq!(fermento::check("sweep-recorded", &both).unwrap_err().code(), invalid);
    fermento::check("proposal-withdrawn", &json!({"id": "p-aaaaaaaa", "why": "answer"})).unwrap();
    let mut twice = answer(good.clone());
    twice["ideas"] = json!([twice["ideas"][0].clone(), twice["ideas"][0].clone()]);
    assert_eq!(fermento::check_answer(&twice).unwrap_err().code(), invalid);
    let mut old = answer(good.clone());
    old["points"] = old["ideas"].take();
    assert_eq!(fermento::check_answer(&old).unwrap_err().code(), invalid);
    let mut withdrawing = answer(good.clone());
    withdrawing["withdraw"] = json!(["p-aaaaaaaa"]);
    fermento::check_answer(&withdrawing).unwrap();
    withdrawing["withdraw"] = json!(["not-an-id"]);
    assert_eq!(fermento::check_answer(&withdrawing).unwrap_err().code(), invalid);
    let mut marked = answer(good);
    marked["ideas"][0]["recommendation"]["clarify"] = json!(format!("one\n{MARKER}\ntwo"));
    assert_eq!(fermento::check_answer(&marked).unwrap_err().code(), invalid);
    // An idea's text is the maintainer's: a heading of a part in it is no break of the answer, never written there.
    let mut heading = answer(json!(null));
    heading["ideas"][0].as_object_mut().unwrap().remove("edit");
    heading["ideas"][0]["recommendation"]["point"] = json!("x\n## Agent [output]");
    assert_eq!(fermento::check_answer(&heading).unwrap_err().code(), invalid);
    heading["ideas"][0]["recommendation"]["point"] = json!("x");
    heading["ideas"][0]["idea"] = json!(format!("```\n## Agent [output]\nMAESTRO:\n{MARKER}\n```"));
    fermento::check_answer(&heading).unwrap();
}

fn tool(skills: &'static [&'static str]) -> Program {
    Program { adapter: Some("a"), executable: "fake-tool", version: &[], tokens: false, skills }
}

#[test]
fn req_fer_10_the_names_of_skills_outside_the_project_are_listed_for_check_and_status() {
    let base = tmp("skills");
    let (home, domain) = (base.join("home"), base.join("domain"));
    for dir in [
        "home/.tool/skills/alpha",
        "home/.tool/skills/fermento",
        "home/.other/skills/beta",
        "domain/skills/fermento",
        "domain/skills/mine",
    ] {
        std::fs::create_dir_all(base.join(dir)).unwrap();
    }
    // A file, a hidden folder and a link: only folders and links are skills, hidden ones are not; nothing is opened.
    std::fs::write(home.join(".tool/skills/README"), "not a skill").unwrap();
    std::fs::create_dir(home.join(".tool/skills/.system")).unwrap();
    std::os::unix::fs::symlink("alpha", home.join(".tool/skills/linked")).unwrap();
    std::fs::write(home.join(".tool/skills/alpha/SKILL.md"), "secret text of a skill").unwrap();
    let modules =
        [tool(&[".tool/skills", ".other/skills", ".absent/skills"]), tool(&[]), tool(&[".unreadable/skills"])];
    let got = fermento::skills(&modules, Some(&home), &domain);
    assert_eq!(
        got,
        json!([{"tool": "fake-tool", "listed": true, "names": ["alpha", "beta", "fermento", "linked"], "shadows": ["fermento"]},
               {"tool": "fake-tool", "listed": true, "names": [], "shadows": []}]),
    );
    // Formula 1e point 5: `check` and `status` show them, a name an approved skill bears with its warning, `unknown`
    // for a folder that could not be listed.
    let shown = json!([{"tool": "claude", "listed": true, "names": ["fermento", "zeta"], "shadows": ["fermento"]},
                       {"tool": "codex", "listed": false, "names": [], "shadows": []},
                       {"tool": "other", "listed": true, "names": [], "shadows": []}]);
    assert_eq!(
        fermento::skills_text("en", &shown),
        "Skills the tools load from outside the project\n- claude: fermento, zeta\n  - claude loads a skill named \
         fermento, which is also an approved skill of this project.\n- codex: unknown, a folder could not be listed\n\
         - other: none\n"
    );
    // A folder that cannot be listed is `unknown`, never empty; so is any folder with no home to look under.
    let closed = home.join(".unreadable/skills");
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).unwrap();
    let got = fermento::skills(&modules[2..], Some(&home), &domain);
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(got, json!([{"tool": "fake-tool", "listed": false, "names": [], "shadows": []}]));
    assert_eq!(fermento::skills(&modules[..1], None, &domain)[0]["listed"], json!(false));
    // No module that declares a folder, no entry; and the project's skills folder as a link is not followed.
    assert_eq!(fermento::skills(&[tool(&[])], Some(&home), &domain), json!([]));
    std::fs::rename(domain.join("skills"), base.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(base.join("elsewhere"), domain.join("skills")).unwrap();
    assert_eq!(fermento::skills(&modules[..1], Some(&home), &domain)[0]["shadows"], json!([]));
    // The skills were not touched.
    assert_eq!(std::fs::read_to_string(home.join(".tool/skills/alpha/SKILL.md")).unwrap(), "secret text of a skill");
}

#[test]
fn req_reg_6_a_decision_in_the_alambique_belongs_to_no_fermento() {
    let two = "2. Second point.";
    let f = Fixture::new("incorporated", false);
    write(
        &f,
        "fermento-xel",
        &[sweep(vec![recommendation(2, two)], json!([])), proposal("p-aaaaaaaa", 2, two, "**6.1.** A.")],
    );
    // The stream opens with the baseline; the proposal starts from the text approved and gives the result it predicted.
    write(
        &f,
        "alambique",
        &[
            person("alambique-baseline", json!({"digest": H})),
            person("proposal-incorporated", json!({"id": "p-aaaaaaaa", "result": H})),
        ],
    );
    let all = fermento::proposals(&f.replay()).unwrap();
    assert_eq!(all["p-aaaaaaaa"].state, "incorporated");
}

#[test]
fn req_reg_6_a_payload_of_the_wrong_shape_is_refused_where_it_is_written_and_one_of_the_wrong_content_is_not() {
    let f = Fixture::new("shapes", false);
    let try_append = |d: Draft| {
        let mut s = Session::begin(&f.domain, None, &f.verifier()).unwrap();
        let head = s.head("fermento-xel").unwrap();
        let signer = d.say.is_some().then(|| f.signer());
        s.append("fermento-xel", head.as_ref(), &d, signer.as_ref().map(|s| s as &dyn Sign))
            .map(|_| ())
            .map_err(|e| e.code())
    };
    let wrong = [
        sweep_with(json!({"input": 1})),
        Draft { actor: json!({"kind": "fabrewk"}), ..agent("proposal-withdrawn", json!({"id": "p-aaaaaaaa"})) },
        person("proposal-discarded", json!({"id": 5})),
        agent("proposal-recorded", json!({"id": "p-aaaaaaaa"})),
    ];
    for d in wrong {
        let kind = d.kind.clone();
        assert_eq!(try_append(d), Err(Some(Code::RecordVersionUnknown)), "{kind}");
    }
    // Content is held on replay with the record's table: written, it passes the shape.
    assert_eq!(try_append(sweep(vec![recommendation(2, "2. x"), recommendation(2, "2. x")], json!([]))), Ok(()));
}

fn sweep_with(payload: Value) -> Draft {
    agent("sweep-recorded", payload)
}

#[test]
fn req_fer_4_a_proposal_waits_in_the_answer_though_the_sweep_names_no_idea() {
    let f = Fixture::new("waiting", false);
    write(&f, "fermento-xel", &[swept(vec![]), proposal_for("p-aaaaaaaa", "Gone.", "**6.1.** A.")]);
    let en = fermento::answer(&f.replay(), "xel", "en");
    assert!(en.contains("fabrewk discard p-aaaaaaaa"), "{en}");
}

#[test]
fn refusal_fermento_missing_is_only_for_a_file_that_is_not_there() {
    let domain = tmp("read-error");
    assert_eq!(fermento::read(&domain, "xel").unwrap_err().code(), Some(Code::FermentoMissing));
    // The maintainer's directory is a file: the file system's own error, not a missing fermento.
    std::fs::write(domain.join("xel"), "not a directory").unwrap();
    let got = fermento::read(&domain, "xel").unwrap_err().code();
    assert_ne!(got, Some(Code::FermentoMissing));
    // Formula 1e point 2: a fermento that is not there, as in a clone, opens as a new one in the maintainer's language.
    let clone = tmp("clone");
    let (text, parts) = fermento::open(&clone, "xel", "es").unwrap();
    assert!(text.ends_with("## Maestro [input]\n\n## Agente [output]\n") && parts.input(&text) == "\n", "{text}");
    assert!(!clone.join("xel").exists());
}

#[test]
fn req_fer_1_a_break_is_a_line_feed_or_a_carriage_return_and_a_line_feed() {
    let marker = block("xel");
    // A fence closed by a line that ends in CRLF closes, so the separator after it stands outside.
    let closed = format!("```\ncode\n```\r\n{marker}");
    assert!(split(&closed).is_ok());
    // The same, a document broken only by CRLF, and a fence left open by it.
    let all = format!("# Fermento\n\n1. One.\n\n```\ncode\n```\n\n{marker}").replace('\n', "\r\n");
    let parts = fermento::split(&all, "xel").unwrap();
    assert!(parts.input(&all).ends_with("```\r\n\r\n"));
    assert_eq!(split(&format!("```\r\ncode\r\n{marker}")), Err(Code::SeparatorMissing));
}
