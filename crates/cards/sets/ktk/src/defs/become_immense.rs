use crate::ids::BECOME_IMMENSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Become Immense: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Target creature gets +6/+6 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BECOME_IMMENSE, "Become Immense", "{5}{G}")
        .with_keywords(&[Keyword::Delve])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 6, 6))
}
