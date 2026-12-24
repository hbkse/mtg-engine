use crate::helpers::*;
use crate::ids::DRAGON_BLOOD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Dragon Blood: {3}, {T}: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGON_BLOOD, "Dragon Blood", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{3}, {T}: Put a +1/+1 counter on target creature."),
    )
}
