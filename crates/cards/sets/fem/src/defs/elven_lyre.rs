use crate::helpers::*;
use crate::ids::ELVEN_LYRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Elven Lyre: {1}, {T}, Sacrifice this artifact: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELVEN_LYRE, "Elven Lyre", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text(
            "{1}, {T}, Sacrifice this artifact: Target creature gets +2/+2 until end of turn.",
        ),
    )
}
