use crate::helpers::*;
use crate::ids::SKYLINE_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Skyline Scout: Whenever this creature attacks, you may pay {1}{W}. If you do, it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYLINE_SCOUT,
        "Skyline Scout",
        "{1}{W}",
        &["Human", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_keyword(Objects::This, Flying))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {1}{W}. If you do, it gains flying until end of turn."),
    )
}
