use crate::helpers::*;
use crate::ids::EIDOLON_OF_INSPIRATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Eidolon of Inspiration: At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_INSPIRATION,
        "Eidolon of Inspiration",
        "{1}{W}{W}",
        &["Spirit"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::pump(0, 2, 0),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn."),
    )
}
