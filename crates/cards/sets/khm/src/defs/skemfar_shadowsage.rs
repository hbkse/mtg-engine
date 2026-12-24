use crate::ids::SKEMFAR_SHADOWSAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Skemfar Shadowsage: When this creature enters, choose one —
// • Each opponent loses X life, where X is the greatest number of creatures you control that have a creature type in common.
// • You gain X life, where X is the greatest number of creatures you control that have a creature type in common.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::GreatestNumberSharingACreatureType,
    };
    CardDefinition::creature(
        SKEMFAR_SHADOWSAGE,
        "Skemfar Shadowsage",
        "{3}{B}",
        &["Elf", "Cleric"],
        2,
        5,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: x(),
                    },
                ),
                (
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: x(),
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
