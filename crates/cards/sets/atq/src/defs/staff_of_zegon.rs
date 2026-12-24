use crate::helpers::*;
use crate::ids::STAFF_OF_ZEGON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Staff of Zegon: {3}, {T}: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_ZEGON, "Staff of Zegon", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{3}, {T}: Target creature gets -2/-0 until end of turn."),
    )
}
