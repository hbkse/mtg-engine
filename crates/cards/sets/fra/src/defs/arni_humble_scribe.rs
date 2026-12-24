use crate::helpers::*;
use crate::ids::ARNI_HUMBLE_SCRIBE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arni, Humble Scribe: Whenever another nontoken creature you control enters, untap Arni. {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNI_HUMBLE_SCRIBE,
        "Arni, Humble Scribe",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other().token(false)),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever another nontoken creature you control enters, untap Arni."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
}
