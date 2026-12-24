use crate::ids::CAULDRON_HAZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cauldron Haze: Choose any number of target creatures. Each of those creatures gains persist until end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAULDRON_HAZE, "Cauldron Haze", "{1}{W/B}").spell(
        vec![TargetSpec::creature().any_number()],
        Effect::gain_ability(Objects::EachTarget, Ability::persist()),
    )
}
