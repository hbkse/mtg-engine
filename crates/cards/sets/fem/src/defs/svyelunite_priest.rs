use crate::helpers::*;
use crate::ids::SVYELUNITE_PRIEST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Svyelunite Priest: {U}{U}, {T}: Target creature gains shroud until end of turn. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SVYELUNITE_PRIEST,
        "Svyelunite Priest",
        "{1}{U}",
        &["Merfolk", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![mana("{U}{U}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
            )
        })
        .with_text("{U}{U}, {T}: Target creature gains shroud until end of turn. Activate only during your upkeep."),
    )
}
