use crate::ids::INVERSION_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Inversion Behemoth: At the beginning of combat on your turn, switch the power and toughness of each of any number of target creatures until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVERSION_BEHEMOTH,
        "Inversion Behemoth",
        "{2}{C}{C}",
        &["Eldrazi"],
        2,
        9,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().any_number()],
            // Rule 613.4d: the switch applies after every other effect.
            Effect::until_end_of_turn(
                Objects::EachTarget,
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        )
        .with_text("At the beginning of combat on your turn, switch the power and toughness of each of any number of target creatures until end of turn."),
    )
}
