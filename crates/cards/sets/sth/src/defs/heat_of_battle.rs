use crate::ids::HEAT_OF_BATTLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Heat of Battle: Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEAT_OF_BATTLE, "Heat of Battle", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::creature(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller."),
    )
}
