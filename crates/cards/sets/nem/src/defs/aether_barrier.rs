use crate::helpers::*;
use crate::ids::AETHER_BARRIER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Aether Barrier: Whenever a player casts a creature spell, that player sacrifices a permanent of their choice unless they pay {1}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_BARRIER, "Aether Barrier", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with_type(mtg_engine_core::card::CardType::Creature),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent(),
                    count: Amount::Fixed(1),
                })),
            },
        )
        .with_text("Whenever a player casts a creature spell, that player sacrifices a permanent of their choice unless they pay {1}."),
    )
}
