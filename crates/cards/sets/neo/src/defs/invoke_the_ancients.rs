use crate::helpers::*;
use crate::ids::INVOKE_THE_ANCIENTS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Invoke the Ancients: Create two 4/5 green Spirit creature tokens. For each of them, put your choice of a reach counter, a vigilance counter, or a trample counter on it.
pub fn card() -> CardDefinition {
    // Rule 608.2d: "your choice of" is made as it resolves, for each token
    // in turn (the one chosen next among those still without a counter).
    let counter_choice = |on: Objects| {
        Effect::ChoiceOf(
            ["reach", "vigilance", "trample"]
                .iter()
                .map(|kind| put_counters(on.clone(), named(kind), 1))
                .collect(),
        )
    };
    let tokens = || ObjectFilter::creature().among(Objects::named("created"));
    CardDefinition::sorcery(
        INVOKE_THE_ANCIENTS,
        "Invoke the Ancients",
        "{1}{G}{G}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("neo", token_ids::SPIRIT_4_5_GREEN), 2).named("created"),
            // Rule 608.2c: both tokens are created together.
            // "For each of them" (ruling): every token this created (a
            // replacement may make more than two), one at a time, each a
            // choice of its own (608.2d).
            Effect::Repeat {
                times: Amount::Aggregate {
                    over: Objects::Matching(tokens()),
                    what: Aggregate::Count,
                },
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ["reach", "vigilance", "trample"]
                            .iter()
                            .fold(tokens(), |f, kind| {
                                f.except(ObjectFilter::creature().with_counter(named(kind)))
                            }),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    counter_choice(Objects::named("chosen")),
                ])),
            },
        ]),
    )
}
