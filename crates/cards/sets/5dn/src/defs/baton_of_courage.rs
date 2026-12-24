use crate::helpers::*;
use crate::ids::BATON_OF_COURAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Baton of Courage: Flash
// Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// Remove a charge counter from this artifact: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BATON_OF_COURAGE, "Baton of Courage", "{3}")
.with_keywords(&[Keyword::Flash])
.sunburst()
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("charge"), count: 1 }], vec![TargetSpec::creature()], Effect::pump(0, 1, 1)).with_text("Remove a charge counter from this artifact: Target creature gets +1/+1 until end of turn."))
}
