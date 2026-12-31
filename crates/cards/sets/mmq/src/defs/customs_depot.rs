use crate::helpers::*;
use crate::ids::CUSTOMS_DEPOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Customs Depot: Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CUSTOMS_DEPOT, "Customs Depot", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(draw_then_discard(1, 1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard a card."),
    )
}
