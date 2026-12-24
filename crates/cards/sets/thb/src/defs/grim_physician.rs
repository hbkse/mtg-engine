use crate::helpers::*;
use crate::ids::GRIM_PHYSICIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Physician: When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_PHYSICIAN, "Grim Physician", "{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![TargetSpec::object(opponents_creatures())],
                Effect::pump(0, -1, -1),
            )
            .with_text("When this creature dies, target creature an opponent controls gets -1/-1 until end of turn."),
        )
}
