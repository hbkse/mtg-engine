use crate::helpers::*;
use crate::ids::VULSHOK_BATTLEMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Vulshok Battlemaster: Haste
// When this creature enters, attach all Equipment on the battlefield to it. (Control of the Equipment doesn't change.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VULSHOK_BATTLEMASTER, "Vulshok Battlemaster", "{4}{R}", &["Human", "Warrior"], 2, 2)
.with_keywords(&[Keyword::Haste])
.with_ability(Ability::when_enters(Effect::Attach { what: Objects::Matching(equipment()), to: Objects::This }).with_text("When this creature enters, attach all Equipment on the battlefield to it. (Control of the Equipment doesn't change.)"))
}
