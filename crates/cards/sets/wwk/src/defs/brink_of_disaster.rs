use crate::ids::BRINK_OF_DISASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brink of Disaster: Enchant creature or land
// When enchanted permanent becomes tapped, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BRINK_OF_DISASTER,
        "Brink of Disaster",
        "{2}{B}{B}",
        ObjectFilter::permanent().any_type(&[Creature, Land]),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted permanent becomes tapped, destroy it."),
    )
}
