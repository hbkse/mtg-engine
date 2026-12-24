use crate::ids::BLIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blight: Enchant land
// When enchanted land becomes tapped, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLIGHT,
        "Blight",
        "{B}{B}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted land becomes tapped, destroy it."),
    )
}
