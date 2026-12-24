use crate::ids::FUNGAL_FORTITUDE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fungal Fortitude: Flash
// Enchant creature
// Enchanted creature gets +2/+0.
// When enchanted creature dies, return it to the battlefield tapped under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FUNGAL_FORTITUDE,
        "Fungal Fortitude",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text("When enchanted creature dies, return it to the battlefield tapped under its owner's control."),
    )
}
