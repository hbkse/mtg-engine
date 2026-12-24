use crate::ids::FEROCITY_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ferocity of the Hunt: Flash Enchant creature Enchanted creature gets +1/+0 and has deathtouch. When enchanted creature dies, return that card to the battlefield tapped under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEROCITY_OF_THE_HUNT,
        "Ferocity of the Hunt",
        "{1}{B/G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Deathtouch))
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
        .with_text("When enchanted creature dies, return that card to the battlefield tapped under its owner's control."),
    )
}
