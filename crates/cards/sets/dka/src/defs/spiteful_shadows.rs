use crate::ids::SPITEFUL_SHADOWS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Spiteful Shadows: Enchant creature
// Whenever enchanted creature is dealt damage, it deals that much damage to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SPITEFUL_SHADOWS, "Spiteful Shadows", "{1}{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature is dealt damage, it deals that much damage to its controller."),
    )
}
