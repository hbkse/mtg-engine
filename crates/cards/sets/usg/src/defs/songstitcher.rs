use crate::helpers::*;
use crate::ids::SONGSTITCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Songstitcher: {1}{W}: Prevent all combat damage that would be dealt this turn by target attacking creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SONGSTITCHER, "Songstitcher", "{W}", &["Human", "Cleric"], 1, 1)
.with_ability(Ability::activated(vec![mana("{1}{W}")], vec![TargetSpec::object(ObjectFilter::creature().attacking().with_keyword(Keyword::Flying))], DamageShield::dealt_by(Objects::Target(0)).combat().effect()).with_text("{1}{W}: Prevent all combat damage that would be dealt this turn by target attacking creature with flying."))
}
