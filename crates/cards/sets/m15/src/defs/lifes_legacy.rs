use crate::ids::LIFES_LEGACY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Life's Legacy: As an additional cost to cast this spell, sacrifice a creature.
// Draw cards equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIFES_LEGACY, "Life's Legacy", "{1}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![],
            // Its power as it last existed on the battlefield (608.2h).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
}
