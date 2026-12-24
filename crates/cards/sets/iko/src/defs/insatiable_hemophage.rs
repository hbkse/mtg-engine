use crate::ids::INSATIABLE_HEMOPHAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Insatiable Hemophage: Mutate {2}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Deathtouch
// Whenever this creature mutates, each opponent loses X life and you gain X life, where X is the number of times this creature has mutated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_HEMOPHAGE,
        "Insatiable Hemophage",
        "{3}{B}",
        &["Nightmare"],
        3,
        3,
    )
    .mutate("{2}{B}")
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::times_this_mutated(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::times_this_mutated(),
                },
            ]),
        )
        .with_text("Whenever this creature mutates, each opponent loses X life and you gain X life, where X is the number of times this creature has mutated."),
    )
}
