use crate::helpers::*;
use crate::ids::INFUSED_ARROWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Infused Arrows: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// {T}, Remove X charge counters from this artifact: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::artifact(INFUSED_ARROWS, "Infused Arrows", "{4}")
.sunburst()
.with_ability(Ability::activated(vec![Cost::Tap, Cost::RemoveXCounters(named("charge"))], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: minus_x(), toughness: minus_x() }).with_text("{T}, Remove X charge counters from this artifact: Target creature gets -X/-X until end of turn."))
}
