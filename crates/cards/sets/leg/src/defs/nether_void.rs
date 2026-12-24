use crate::helpers::*;
use crate::ids::NETHER_VOID;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Nether Void: Whenever a player casts a spell, counter it unless that player pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NETHER_VOID, "Nether Void", "{3}{B}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever a player casts a spell, counter it unless that player pays {3}."),
        )
}
