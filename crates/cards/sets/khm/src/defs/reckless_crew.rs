use crate::helpers::*;
use crate::ids::RECKLESS_CREW;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Reckless Crew: Create X 2/1 red Dwarf Berserker creature tokens, where X is the number of Vehicles you control plus the number of Equipment you control. For each of those tokens, you may attach an Equipment you control to it.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    let those_tokens = || ObjectFilter::permanent().among(Objects::named("created"));
    CardDefinition::sorcery(RECKLESS_CREW, "Reckless Crew", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("khm", token_ids::DWARF_BERSERKER),
                Amount::Minus(
                    Box::new(count(
                        ObjectFilter::permanent().subtype("Vehicle").you_control(),
                    )),
                    Box::new(Amount::Scaled(Box::new(count(equipment())), -1)),
                ),
            )
            .named("created"),
            // Rule 608.2c: once per token, "it" each in turn; an Equipment
            // already put on one of them can't go on another (the
            // rulings: one each, all of them attached).
            Effect::ForEachObject {
                what: Objects::Matching(those_tokens()),
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: equipment().with(Predicate::Not(Box::new(Predicate::AttachedTo(
                            Box::new(those_tokens()),
                        )))),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::Affected,
                    },
                ])),
            },
        ]),
    )
}
