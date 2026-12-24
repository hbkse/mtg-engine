use crate::ids::ALACRIAN_JAGUAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Alacrian Jaguar: Vigilance
// Whenever this creature attacks while saddled, it gets +2/+2 until end of turn.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALACRIAN_JAGUAR,
        "Alacrian Jaguar",
        "{4}{G}",
        &["Cat", "Mount"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever this creature attacks while saddled, it gets +2/+2 until end of turn.",
        ),
    )
    .with_ability(Ability::saddle(1))
}
