use crate::helpers::*;
use crate::ids::WILD_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wild Might: Target creature gets +1/+1 until end of turn. That creature gets an additional +4/+4 until end of turn unless any player pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_MIGHT, "Wild Might", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            unless_any_player_pays(cost("{2}"), Effect::pump(0, 4, 4)),
        ]),
    )
}
