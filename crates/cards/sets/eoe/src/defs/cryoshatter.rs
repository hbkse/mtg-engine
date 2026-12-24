use crate::ids::CRYOSHATTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cryoshatter: Enchant creature
// Enchanted creature gets -5/-0.
// When enchanted creature becomes tapped or is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CRYOSHATTER, "Cryoshatter", "{U}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -5, 0))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::becomes_tapped(ObjectFilter::attached()),
                    Trigger::dealt_damage(ObjectFilter::attached()),
                ]),
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("When enchanted creature becomes tapped or is dealt damage, destroy it."),
        )
}
