use crate::helpers::*;
use crate::ids::PIT_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Pit Raptor: Flying, first strike
// At the beginning of your upkeep, sacrifice this creature unless you pay {2}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIT_RAPTOR,
        "Pit Raptor",
        "{2}{B}{B}",
        &["Bird", "Mercenary"],
        4,
        3,
    )
    .with_keywords(&[Flying, FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {2}{B}{B}.",
        ),
    )
}
