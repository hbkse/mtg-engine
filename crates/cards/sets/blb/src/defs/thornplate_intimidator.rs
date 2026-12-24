use crate::helpers::*;
use crate::ids::THORNPLATE_INTIMIDATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thornplate Intimidator: Offspring {3} (You may pay an additional {3} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// When this creature enters, target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNPLATE_INTIMIDATOR,
        "Thornplate Intimidator",
        "{3}{B}",
        &["Rat", "Rogue"],
        4,
        3,
    )
    .offspring("{3}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::Target(0)))),
            },
        )
        .with_text("When this creature enters, target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card."),
    )
}
