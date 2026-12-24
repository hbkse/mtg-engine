use crate::helpers::*;
use crate::ids::ELVEN_FORTRESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elven Fortress: {1}{G}: Target blocking creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELVEN_FORTRESS, "Elven Fortress", "{G}").with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::pump(0, 0, 1),
        )
        .with_text("{1}{G}: Target blocking creature gets +0/+1 until end of turn."),
    )
}
