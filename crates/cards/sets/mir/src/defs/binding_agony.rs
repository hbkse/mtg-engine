use crate::ids::BINDING_AGONY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Binding Agony: Enchant creature
// Whenever enchanted creature is dealt damage, this Aura deals that much damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BINDING_AGONY,
        "Binding Agony",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature is dealt damage, this Aura deals that much damage to that creature's controller."),
    )
}
