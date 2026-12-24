use crate::helpers::*;
use crate::ids::FESTERING_NEWT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Festering Newt: When this creature dies, target creature an opponent controls gets -1/-1 until end of turn. That creature gets -4/-4 instead if you control a creature named Bogbrew Witch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FESTERING_NEWT,
        "Festering Newt",
        "{B}",
        &["Salamander"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::if_else(
                you_control_one(ObjectFilter::creature().you_control().named("Bogbrew Witch")),
                Effect::pump(0, -4, -4),
                Effect::pump(0, -1, -1),
            ),
        )
        .with_text("When this creature dies, target creature an opponent controls gets -1/-1 until end of turn. That creature gets -4/-4 instead if you control a creature named Bogbrew Witch."),
    )
}
