use crate::ids::RAFFINES_INFORMANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Raffine's Informant: When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFFINES_INFORMANT,
        "Raffine's Informant",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
}
