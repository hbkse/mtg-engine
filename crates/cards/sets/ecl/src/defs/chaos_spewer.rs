use crate::helpers::*;
use crate::ids::CHAOS_SPEWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Chaos Spewer: When this creature enters, you may pay {2}. If you don't, blight 2. (To blight 2, put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAOS_SPEWER,
        "Chaos Spewer",
        "{2}{B/R}",
        &["Goblin", "Warlock"],
        5,
        4,
    )
    .with_ability(
        // Rule 118.12: "you may pay"; blight 2 (701.68a) if you don't.
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::blight(2))),
        })
        .with_text("When this creature enters, you may pay {2}. If you don't, blight 2."),
    )
}
