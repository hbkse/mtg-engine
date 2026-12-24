use crate::helpers::*;
use crate::ids::THOUGHTWEFT_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thoughtweft Lieutenant: Whenever this creature or another Kithkin you control enters, target creature you control gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTWEFT_LIEUTENANT,
        "Thoughtweft Lieutenant",
        "{G}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Kithkin")
                        .other(),
                ),
            ]),
            vec![TargetSpec::object(creatures_you_control())],
            pump_and_grant(0, 1, 1, Trample),
        )
        .with_text("Whenever this creature or another Kithkin you control enters, target creature you control gets +1/+1 and gains trample until end of turn."),
    )
}
