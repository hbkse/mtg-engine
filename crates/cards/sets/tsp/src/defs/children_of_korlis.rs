use crate::ids::CHILDREN_OF_KORLIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, Window};

// Children of Korlis: Sacrifice this creature: You gain life equal to the life you've lost this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILDREN_OF_KORLIS,
        "Children of Korlis",
        "{W}",
        &["Human", "Rebel", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::SumEvents {
                    event: EventFilter::life_lost(Who::You),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text(
            "Sacrifice this creature: You gain life equal to the life you've lost this turn.",
        ),
    )
}
