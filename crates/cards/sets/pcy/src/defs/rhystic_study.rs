use crate::helpers::*;
use crate::ids::RHYSTIC_STUDY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rhystic Study: Whenever an opponent casts a spell, you may draw a card unless that player pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RHYSTIC_STUDY, "Rhystic Study", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            // The "may" comes after the payment (rule 118.12).
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                })),
            },
        )
        .with_text(
            "Whenever an opponent casts a spell, you may draw a card unless that player pays {1}.",
        ),
    )
}
