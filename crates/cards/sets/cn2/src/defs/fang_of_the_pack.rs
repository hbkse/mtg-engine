use crate::helpers::*;
use crate::ids::FANG_OF_THE_PACK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Fang of the Pack: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// At the beginning of combat on your turn, another target creature you control gains melee until end of turn. (If a creature has multiple instances of melee, each triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_OF_THE_PACK,
        "Fang of the Pack",
        "{5}{G}",
        &["Wolf"],
        5,
        3,
    )
    .with_ability(Ability::melee())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_ability(Objects::Target(0), Ability::melee()),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gains melee until end of turn."),
    )
}
