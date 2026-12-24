use crate::helpers::*;
use crate::ids::FURIOUS_BELLOW;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Furious Bellow: Target creature gets +3/+0 and gains first strike until end of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FURIOUS_BELLOW, "Furious Bellow", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![pump_and_grant(0, 3, 0, FirstStrike), Effect::scry(1)]),
    )
}
