use crate::helpers::*;
use crate::ids::SMELLERBEE_REBEL_FIGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Smellerbee, Rebel Fighter: First strike
// Other creatures you control have haste.
// Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMELLERBEE_REBEL_FIGHTER,
        "Smellerbee, Rebel Fighter",
        "{3}{R}",
        &["Human", "Rebel", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![], // A hand can be discarded even when it's empty (rule 701.9b).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: count(ObjectFilter::creature().attacking()),
                    },
                ])),
            },
        )
        .with_text("Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to the number of attacking creatures."),
    )
}
