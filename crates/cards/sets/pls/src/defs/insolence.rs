use crate::ids::INSOLENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Insolence: Enchant creature
// Whenever enchanted creature becomes tapped, this Aura deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(INSOLENCE, "Insolence", "{2}{R}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted creature becomes tapped, this Aura deals 2 damage to that creature's controller."),
    )
}
