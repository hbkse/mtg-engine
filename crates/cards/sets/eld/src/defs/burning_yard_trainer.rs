use crate::ids::BURNING_YARD_TRAINER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning-Yard Trainer: Trample, haste
// When this creature enters, another target Knight you control gets +2/+2 and gains trample and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_YARD_TRAINER,
        "Burning-Yard Trainer",
        "{4}{R}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Knight")
                    .you_control()
                    .other(),
            )],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_text("When this creature enters, another target Knight you control gets +2/+2 and gains trample and haste until end of turn."),
    )
}
