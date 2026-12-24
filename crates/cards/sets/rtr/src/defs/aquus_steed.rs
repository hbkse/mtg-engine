use crate::helpers::*;
use crate::ids::AQUUS_STEED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aquus Steed: {2}{U}, {T}: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AQUUS_STEED, "Aquus Steed", "{3}{U}", &["Beast"], 1, 3).with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{2}{U}, {T}: Target creature gets -2/-0 until end of turn."),
    )
}
