use crate::helpers::*;
use crate::ids::GREATER_GOOD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Greater Good: Sacrifice a creature: Draw cards equal to the sacrificed creature's power, then discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GREATER_GOOD, "Greater Good", "{2}{G}{G}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature().you_control())],
            vec![],
            Effect::seq(vec![
                // Its power as it last existed on the battlefield (608.2h).
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
                discard(3),
            ]),
        )
        .with_text("Sacrifice a creature: Draw cards equal to the sacrificed creature's power, then discard three cards."),
    )
}
