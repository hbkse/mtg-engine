use crate::helpers::*;
use crate::ids::SACRED_ARMORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sacred Armory: {2}: Target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SACRED_ARMORY, "Sacred Armory", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 0),
        )
        .with_text("{2}: Target creature gets +1/+0 until end of turn."),
    )
}
