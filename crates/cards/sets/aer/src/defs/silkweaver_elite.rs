use crate::helpers::*;
use crate::ids::SILKWEAVER_ELITE;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Silkweaver Elite: Reach (This creature can block creatures with flying.)
// Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILKWEAVER_ELITE,
        "Silkweaver Elite",
        "{2}{G}",
        &["Elf", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered_if(Trigger::this_enters(), revolt(), vec![], Effect::draw(1))
            .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, draw a card."),
    )
}
