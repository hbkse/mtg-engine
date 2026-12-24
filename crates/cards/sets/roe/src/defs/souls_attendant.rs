use crate::ids::SOULS_ATTENDANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soul's Attendant: Whenever another creature enters, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULS_ATTENDANT,
        "Soul's Attendant",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever another creature enters, you may gain 1 life."),
    )
}
