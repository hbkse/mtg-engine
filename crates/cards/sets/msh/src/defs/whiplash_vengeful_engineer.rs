use crate::helpers::*;
use crate::ids::WHIPLASH_VENGEFUL_ENGINEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Whiplash, Vengeful Engineer: Whiplash enters tapped.
// Whenever Whiplash attacks, if he's equipped, each opponent loses X life and you gain X life, where X is the number of Equipment attached to him.
pub fn card() -> CardDefinition {
    let equipment_attached = || {
        count(
            ObjectFilter::permanent()
                .subtype("Equipment")
                .attached_to_this(),
        )
    };
    CardDefinition::creature(
        WHIPLASH_VENGEFUL_ENGINEER,
        "Whiplash, Vengeful Engineer",
        "{B}",
        &["Human", "Artificer", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().equipped(true),
            },
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: equipment_attached(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: equipment_attached(),
                },
            ]),
        )
        .with_text("Whenever Whiplash attacks, if he's equipped, each opponent loses X life and you gain X life, where X is the number of Equipment attached to him."),
    )
}
