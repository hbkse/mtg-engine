use crate::helpers::*;
use crate::ids::GRUUL_SCRAPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Gruul Scrapper: When this creature enters, if {R} was spent to cast it, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUUL_SCRAPPER,
        "Gruul Scrapper",
        "{3}{G}",
        &["Human", "Berserker"],
        3,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::Red),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("When this creature enters, if {R} was spent to cast it, it gains haste until end of turn."),
    )
}
