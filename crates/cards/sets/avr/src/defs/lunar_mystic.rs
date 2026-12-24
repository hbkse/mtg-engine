use crate::helpers::*;
use crate::ids::LUNAR_MYSTIC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Lunar Mystic: Whenever you cast an instant spell, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUNAR_MYSTIC,
        "Lunar Mystic",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Instant)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast an instant spell, you may pay {1}. If you do, draw a card."),
    )
}
