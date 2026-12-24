use crate::ids::STAND_FIRM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stand Firm: Target creature gets +1/+1 until end of turn. Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAND_FIRM, "Stand Firm", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::scry(2)]),
    )
}
