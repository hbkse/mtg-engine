use crate::ids::LOSE_HOPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lose Hope: Target creature gets -1/-1 until end of turn. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOSE_HOPE, "Lose Hope", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -1, -1), Effect::scry(2)]),
    )
}
