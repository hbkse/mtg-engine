use crate::helpers::*;
use crate::ids::CABAL_TORTURER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cabal Torturer: {B}, {T}: Target creature gets -1/-1 until end of turn.
// Threshold — {3}{B}{B}, {T}: Target creature gets -2/-2 until end of turn. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CABAL_TORTURER, "Cabal Torturer", "{1}{B}{B}", &["Human", "Minion"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{B}"), Cost::Tap], vec![TargetSpec::creature()], Effect::pump(0, -1, -1)).with_text("{B}, {T}: Target creature gets -1/-1 until end of turn."))
    .with_ability(threshold_activated(vec![mana("{3}{B}{B}"), Cost::Tap], vec![TargetSpec::creature()], Effect::pump(0, -2, -2)).with_text("Threshold — {3}{B}{B}, {T}: Target creature gets -2/-2 until end of turn. Activate only if there are seven or more cards in your graveyard."))
}
