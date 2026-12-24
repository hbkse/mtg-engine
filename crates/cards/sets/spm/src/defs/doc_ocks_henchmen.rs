use crate::ids::DOC_OCKS_HENCHMEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Doc Ock's Henchmen: Flash
// Whenever this creature attacks, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOC_OCKS_HENCHMEN,
        "Doc Ock's Henchmen",
        "{2}{U}",
        &["Human", "Villain"],
        2,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_attacks(Effect::connive())
            .with_text("Whenever this creature attacks, it connives."),
    )
}
