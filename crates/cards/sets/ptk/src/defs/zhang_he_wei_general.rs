use crate::helpers::*;
use crate::ids::ZHANG_HE_WEI_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Zhang He, Wei General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Whenever Zhang He attacks, each other creature you control gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZHANG_HE_WEI_GENERAL, "Zhang He, Wei General", "{3}{B}{B}", &["Human", "Soldier"], 4, 2).legendary().with_keywords(&[Keyword::Horsemanship]).with_ability(Ability::when_attacks(Effect::pump(Objects::Matching(creatures_you_control().other()), 1, 0)).with_text("Whenever Zhang He attacks, each other creature you control gets +1/+0 until end of turn."))
}
