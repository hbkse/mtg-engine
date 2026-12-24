use crate::helpers::*;
use crate::ids::BLOOD_FRENZY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Frenzy: Cast this spell only before the combat damage step.
// Target attacking or blocking creature gets +4/+0 until end of turn. Destroy that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOD_FRENZY, "Blood Frenzy", "{1}{R}")
        .with_ability(Ability::CastOnly(Condition::BeforeCombatDamageStep))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::seq(vec![
                Effect::pump(Objects::Target(0), 4, 0),
                at_next_end_step(Effect::Destroy(Objects::Target(0))),
            ]),
        )
}
